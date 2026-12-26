#Requires -Version 7.0

$ErrorActionPreference = 'Stop'
$repoRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).ProviderPath
$coverageRoot = Join-Path $repoRoot 'tmp/coverage'

Push-Location -LiteralPath $repoRoot
try {
    $targetLibDir = rustc --print target-libdir
    if ($LASTEXITCODE -ne 0) { throw 'Could not locate the active Rust toolchain.' }
    $llvmTools = Join-Path (Split-Path -Parent $targetLibDir) 'bin'
    $suffix = if ($IsWindows) { '.exe' } else { '' }
    $llvmProfdata = Join-Path $llvmTools "llvm-profdata$suffix"
    $llvmCov = Join-Path $llvmTools "llvm-cov$suffix"
    if (!(Test-Path -LiteralPath $llvmProfdata -PathType Leaf) -or
        !(Test-Path -LiteralPath $llvmCov -PathType Leaf)) {
        throw 'Install LLVM tools for the active Rust toolchain with rustup component add llvm-tools.'
    }

    $runName = 'run-' + [guid]::NewGuid().ToString('N')
    $runDir = (New-Item -ItemType Directory -Path (Join-Path $coverageRoot $runName) -Force).FullName
    Write-Host "Coverage output: $runDir"

    $targetDir = Join-Path $coverageRoot 'target'
    $messages = cargo rustc --locked -p bevy-destruction --lib --profile test --target-dir $targetDir `
        --message-format=json,json-render-diagnostics -- -C instrument-coverage
    if ($LASTEXITCODE -ne 0) { throw 'Could not build the instrumented game library tests.' }

    $testExecutables = @($messages | ConvertFrom-Json | Where-Object {
        $_.reason -eq 'compiler-artifact' -and $_.profile.test -and
        $_.target.name -eq 'bevy_destruction' -and $_.target.kind -contains 'lib' -and $_.executable
    } | Select-Object -ExpandProperty executable)
    if ($testExecutables.Count -ne 1) { throw 'Expected one game library test executable from Cargo.' }
    $testExecutable = $testExecutables[0]

    Push-Location -LiteralPath (Join-Path $repoRoot 'apps/game')
    $previousProfileFile = $env:LLVM_PROFILE_FILE
    try {
        $env:LLVM_PROFILE_FILE = Join-Path $runDir 'bevy-destruction-%p.profraw'
        & $testExecutable | Tee-Object -FilePath (Join-Path $runDir 'tests.log')
        if ($LASTEXITCODE -ne 0) { throw 'The instrumented game library tests failed.' }
    } finally {
        $env:LLVM_PROFILE_FILE = $previousProfileFile
        Pop-Location
    }

    $rawProfiles = @(Get-ChildItem -LiteralPath $runDir -Filter '*.profraw' -File |
        Select-Object -ExpandProperty FullName)
    if ($rawProfiles.Count -eq 0) { throw 'The instrumented tests produced no coverage profiles.' }
    $profileData = Join-Path $runDir 'bevy-destruction.profdata'
    & $llvmProfdata merge --sparse "--output=$profileData" @rawProfiles
    if ($LASTEXITCODE -ne 0) { throw 'Could not merge the coverage profiles.' }

    $rootPattern = [regex]::Escape($repoRoot).Replace('\\', '[/\\]').Replace('\ ', ' ').Replace('\#', '#')
    $reportArgs = @(
        $testExecutable
        "-instr-profile=$profileData"
        "-include-filename-regex=^$rootPattern[/\\](src|apps[/\\]game[/\\]src)[/\\]"
        '-ignore-filename-regex=[/\\](tests|[^/\\]+_tests|test_fixtures)[.]rs$|[/\\]src[/\\]catalog[/\\]'
    )
    $summary = & $llvmCov report @reportArgs
    if ($LASTEXITCODE -ne 0) { throw 'Could not generate the coverage summary.' }
    if (!($summary -match '^TOTAL\s+[1-9]\d*\s')) { throw 'The coverage report contains no project code.' }
    $summaryPath = Join-Path $runDir 'summary.txt'
    $summary | Set-Content -LiteralPath $summaryPath

    $htmlDir = Join-Path $runDir 'html'
    & $llvmCov show @reportArgs -format=html "-output-dir=$htmlDir" -show-line-counts-or-regions
    if ($LASTEXITCODE -ne 0) { throw 'Could not generate the HTML coverage report.' }

    $summary | Select-Object -First 1
    $summary | Select-String '^TOTAL\s' | ForEach-Object { $_.Line }
    Write-Host "Summary: $summaryPath"
    Write-Host "HTML: $(Join-Path $htmlDir 'index.html')"
} finally {
    Pop-Location
}
