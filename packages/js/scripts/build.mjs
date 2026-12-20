// 构建脚本：分别产出 ESM、CJS 与类型声明，并写入对应的 package.json 标记。
import { execFileSync } from "node:child_process";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const dist = join(root, "dist");
const tsc = join(root, "node_modules", "typescript", "lib", "tsc.js");

rmSync(dist, { recursive: true, force: true });

for (const config of ["tsconfig.esm.json", "tsconfig.cjs.json", "tsconfig.types.json"]) {
  execFileSync(process.execPath, [tsc, "-p", config], { cwd: root, stdio: "inherit" });
}

mkdirSync(join(dist, "esm"), { recursive: true });
mkdirSync(join(dist, "cjs"), { recursive: true });
writeFileSync(join(dist, "esm", "package.json"), JSON.stringify({ type: "module" }, null, 2) + "\n");
writeFileSync(join(dist, "cjs", "package.json"), JSON.stringify({ type: "commonjs" }, null, 2) + "\n");
console.log("build ok: dist/esm, dist/cjs, dist/types");
