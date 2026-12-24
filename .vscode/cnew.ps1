param(
    [Parameter(Mandatory=$true)]
    [string]$Name
)

$projectDir = Join-Path (Get-Location).Path $Name
$srcDir = Join-Path $projectDir "src"

if (Test-Path $projectDir) {
    Write-Host "Project '$Name' already exists." -ForegroundColor Yellow
    exit 1
}

New-Item -ItemType Directory -Path $srcDir -Force | Out-Null

$code = @"
#include <stdio.h>

int main(void) {
    printf("Hello, world!\n");
    return 0;
}
"@

$mainFile = Join-Path $srcDir "main.c"
Set-Content -Path $mainFile -Value $code -Encoding UTF8

Write-Host "Created C project '$Name'." -ForegroundColor Green