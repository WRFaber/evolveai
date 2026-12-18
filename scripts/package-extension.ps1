$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root

Stop-Process -Name evolveai-backend -Force -ErrorAction SilentlyContinue

cargo build --release -p evolveai-backend
if ($LASTEXITCODE -ne 0) { Pop-Location; throw "Rust release build failed" }

$bin = "apps/vscode-extension/bin"
New-Item -ItemType Directory -Force $bin | Out-Null
Copy-Item target/release/evolveai-backend.exe $bin -Force

Push-Location apps/vscode-extension
npm run compile
if ($LASTEXITCODE -ne 0) { Pop-Location; Pop-Location; throw "npm compile failed" }

npm run package
if ($LASTEXITCODE -ne 0) { Pop-Location; Pop-Location; throw "vsce package failed" }

Pop-Location
Pop-Location
Get-ChildItem apps/vscode-extension/*.vsix | Select-Object -ExpandProperty FullName
