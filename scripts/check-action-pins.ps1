$ErrorActionPreference = "Stop"
$workflowRoot = Join-Path (Split-Path $PSScriptRoot -Parent) ".github/workflows"

if (-not (Test-Path $workflowRoot)) {
    throw "No workflows directory found: $workflowRoot"
}

$violations = @()
Get-ChildItem -Path $workflowRoot -Recurse -File | ForEach-Object {
    $file = $_
    Get-Content $file.FullName | ForEach-Object {
        if ($_ -match 'uses:\s*([^\s]+)@([^\s#]+)') {
            $action = $Matches[1]
            $revision = $Matches[2]
            if ($action -notlike "./*" -and $revision -notmatch '^[0-9a-f]{40}$') {
                $violations += "$($file.FullName): $action@$revision"
            }
        }
    }
}

if ($violations.Count -gt 0) {
    throw ("GitHub Actions must be pinned to full 40-character commit SHAs:" + [Environment]::NewLine + ($violations -join [Environment]::NewLine))
}

Write-Host "All external GitHub Actions are pinned to immutable commit SHAs."
