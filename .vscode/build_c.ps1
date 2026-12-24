param(
    [Parameter(Mandatory=$true)][string]$SourceFile,
    [Parameter(Mandatory=$true)][string]$OutExe,
    [Parameter(Mandatory=$true)][string]$OutObj
)

# パスを絶対パスに変換
$SourceFile = [System.IO.Path]::GetFullPath($SourceFile)
$OutExe = [System.IO.Path]::GetFullPath($OutExe)
$OutObj = [System.IO.Path]::GetFullPath($OutObj)

# 出力ディレクトリを作成
$targetDir = Split-Path -Parent $OutExe
New-Item -ItemType Directory -Force -Path $targetDir | Out-Null

# Visual Studioの開発環境を取得
$vsShell = Get-ChildItem "C:\Program Files*\Microsoft Visual Studio\" `
    -Recurse -Filter "Launch-VsDevShell.ps1" `
    -ErrorAction SilentlyContinue |
    Select-Object -First 1 -ExpandProperty FullName

if (-not $vsShell) {
    Write-Error "Visual Studio Build Tools not found."
    exit 1
}

# Visual Studio開発環境を初期化
& $vsShell -Arch amd64 -HostArch amd64 -SkipAutomaticLocation | Out-Null

# 出力ファイルの指定
$baseName = [System.IO.Path]::GetFileNameWithoutExtension($OutExe)

$feArg = "/Fe:" + $OutExe
$foArg = "/Fo:" + $OutObj
$fdArg = "/Fd:" + (Join-Path $targetDir "${baseName}_compiler.pdb")

# 中間ファイルもtargetに集約
Push-Location $targetDir

try {
    cl.exe /source-charset:utf-8 /execution-charset:shift_jis /Zi `
        $feArg $foArg $fdArg $SourceFile

    $result = $LASTEXITCODE
}
finally {
    Pop-Location
}

exit $result