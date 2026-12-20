#!/usr/bin/env python3
"""local-wallpapers 一键检查 / 构建 / 发布脚本。

默认只做检查、测试与构建（dry-run），不会上传任何东西；
只有显式传入 --publish 才会真正发布到 PyPI / npm / crates.io。

用法：
    python scripts/release.py                       # 全部检查 + 构建
    python scripts/release.py --target python       # 只处理 Python
    python scripts/release.py --publish --target js # 真正发布到 npm

凭据全部从环境变量读取，脚本不保存任何 Token：
    PyPI      TWINE_USERNAME / TWINE_PASSWORD（或 ~/.pypirc）
    npm       NODE_AUTH_TOKEN（或已 npm login）
    crates.io CARGO_REGISTRY_TOKEN（或已 cargo login）
"""
from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PYTHON_DIR = ROOT / "packages" / "python"
JS_DIR = ROOT / "packages" / "js"
RUST_DIR = ROOT / "packages" / "rust"
TARGETS = ("python", "js", "rust")


def log(message: str) -> None:
    print(f"\n==> {message}", flush=True)


def fail(message: str):
    print(f"error: {message}", file=sys.stderr)
    raise SystemExit(1)


def run(command, cwd: Path = ROOT, env=None, mask: str | None = None) -> None:
    command = [str(part) for part in command]
    # Windows 上 npm / cargo 等是 .cmd / .exe shim，先解析成完整路径再调用
    resolved = shutil.which(command[0])
    if resolved:
        command[0] = resolved
    display = list(command)
    if mask:
        display = [part.replace(mask, "***") for part in display]
    print("+", " ".join(display), flush=True)
    result = subprocess.run(command, cwd=str(cwd), env=env)
    if result.returncode != 0:
        fail(f"command failed ({result.returncode}): {' '.join(display)}")


def require_tool(name: str) -> None:
    if shutil.which(name) is None:
        fail(f"missing required tool: {name}")


def require_env(name: str, hint: str) -> None:
    if not os.environ.get(name):
        fail(f"environment variable {name} is not set ({hint})")


def read_versions() -> dict:
    """读取各语言里声明的版本号，确保发布前完全同步。"""
    versions = {}
    pyproject = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    match = re.search(r'^version\s*=\s*"([^"]+)"', pyproject, re.MULTILINE)
    versions["packages/python/pyproject.toml"] = match.group(1) if match else None

    init_text = (PYTHON_DIR / "src" / "local_wallpapers" / "__init__.py").read_text(encoding="utf-8")
    match = re.search(r'^__version__\s*=\s*"([^"]+)"', init_text, re.MULTILINE)
    versions["packages/python/.../__init__.py"] = match.group(1) if match else None

    package_json = json.loads((JS_DIR / "package.json").read_text(encoding="utf-8"))
    versions["packages/js/package.json"] = package_json.get("version")

    index_ts = (JS_DIR / "src" / "index.ts").read_text(encoding="utf-8")
    match = re.search(r'^export const version\s*=\s*"([^"]+)"', index_ts, re.MULTILINE)
    versions["packages/js/src/index.ts"] = match.group(1) if match else None

    cargo_toml = (RUST_DIR / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version\s*=\s*"([^"]+)"', cargo_toml, re.MULTILINE)
    versions["packages/rust/Cargo.toml"] = match.group(1) if match else None

    lib_rs = (RUST_DIR / "src" / "lib.rs").read_text(encoding="utf-8")
    match = re.search(r'^pub const VERSION: &str = "([^"]+)"', lib_rs, re.MULTILINE)
    versions["packages/rust/src/lib.rs"] = match.group(1) if match else None
    return versions


def check_versions() -> str:
    log("检查版本号是否同步")
    versions = read_versions()
    for location, value in versions.items():
        print(f"  {location}: {value}")
    distinct = {value for value in versions.values() if value}
    if any(value is None for value in versions.values()) or len(distinct) != 1:
        fail("version numbers are missing or out of sync; bump all locations together")
    return distinct.pop()


def python_steps(version: str, publish: bool, skip_tests: bool) -> None:
    python = sys.executable
    log(f"Python {version}: 检查、构建与校验")
    if not skip_tests:
        if subprocess.run([python, "-c", "import pytest"]).returncode != 0:
            fail("pytest is not installed; run: python -m pip install pytest")
        run([python, "-m", "pytest", "packages/python/tests", "-q"])
    if subprocess.run([python, "-c", "import build, twine"]).returncode != 0:
        fail("build/twine not installed; run: python -m pip install build twine")
    dist = PYTHON_DIR / "dist"
    if dist.exists():
        shutil.rmtree(dist)
    run([python, "-m", "build", str(PYTHON_DIR)])
    artifacts = sorted(str(path) for path in dist.iterdir())
    run([python, "-m", "twine", "check", *artifacts])

    if publish:
        log("Python: 上传到 PyPI")
        if not (os.environ.get("TWINE_PASSWORD") or (Path.home() / ".pypirc").is_file()):
            fail("set TWINE_USERNAME=__token__ and TWINE_PASSWORD=pypi-... (or configure ~/.pypirc)")
        run([python, "-m", "twine", "upload", *artifacts])
    else:
        print("  dry-run: 未上传，加 --publish 才会发布到 PyPI")


def js_steps(version: str, publish: bool, skip_tests: bool) -> None:
    log(f"JavaScript / TypeScript {version}: 检查、构建与打包校验")
    require_tool("npm")
    if not (JS_DIR / "node_modules").exists():
        run(["npm", "ci"], cwd=JS_DIR)
    if skip_tests:
        run(["npm", "run", "build"], cwd=JS_DIR)
    else:
        run(["npm", "test"], cwd=JS_DIR)
    run(["npm", "pack", "--dry-run"], cwd=JS_DIR)

    if publish:
        log("JavaScript / TypeScript: 发布到 npm")
        env = dict(os.environ)
        token = env.get("NODE_AUTH_TOKEN")
        command = ["npm", "publish", "--access", "public"]
        if token:
            command.append(f"--//registry.npmjs.org/:_authToken={token}")
        else:
            print("  NODE_AUTH_TOKEN 未设置，将使用本机 npm login 的登录态")
        run(command, cwd=JS_DIR, env=env, mask=token)
    else:
        print("  dry-run: 未上传，加 --publish 才会发布到 npm")


def rust_steps(version: str, publish: bool, skip_tests: bool) -> None:
    log(f"Rust {version}: 检查、测试与打包校验")
    require_tool("cargo")
    if not skip_tests:
        run(["cargo", "test", "--all-features"], cwd=RUST_DIR)
    run(["cargo", "package", "--allow-dirty"], cwd=RUST_DIR)

    if publish:
        log("Rust: 发布到 crates.io")
        if not (os.environ.get("CARGO_REGISTRY_TOKEN") or (Path.home() / ".cargo" / "credentials.toml").is_file()):
            fail("set CARGO_REGISTRY_TOKEN or run cargo login first")
        run(["cargo", "publish"], cwd=RUST_DIR)
    else:
        print("  dry-run: 未上传，加 --publish 才会发布到 crates.io")


def main() -> None:
    parser = argparse.ArgumentParser(description="local-wallpapers 一键检查 / 构建 / 发布脚本")
    parser.add_argument(
        "--publish",
        action="store_true",
        help="真正上传到注册表（默认只检查与构建，不上传）",
    )
    parser.add_argument(
        "--target",
        choices=("all",) + TARGETS,
        default="all",
        help="要处理的目标，默认 all",
    )
    parser.add_argument("--skip-tests", action="store_true", help="跳过测试，只构建")
    args = parser.parse_args()

    os.chdir(ROOT)
    version = check_versions()
    targets = TARGETS if args.target == "all" else (args.target,)
    handlers = {"python": python_steps, "js": js_steps, "rust": rust_steps}
    for target in targets:
        handlers[target](version, args.publish, args.skip_tests)

    log("完成")
    if not args.publish:
        print("以上为 dry-run：只做了检查与构建，没有上传任何内容。")
        print("确认无误后追加 --publish 再执行即可真正发布。")


if __name__ == "__main__":
    main()
