# local-wallpapers 一键发布脚本（PowerShell 包装）
# 默认 dry-run：只检查与构建，不上传；加 -Publish 才真正发布。
#
# 示例：
#   .\scripts\release.ps1
#   .\scripts\release.ps1 -Target python -Publish
param(
    [switch]$Publish,
    [ValidateSet("all", "python", "js", "rust")]
    [string]$Target = "all",
    [switch]$SkipTests
)

$arguments = @("--target", $Target)
if ($Publish) { $arguments += "--publish" }
if ($SkipTests) { $arguments += "--skip-tests" }

$script = Join-Path $PSScriptRoot "release.py"
python $script @arguments
exit $LASTEXITCODE
