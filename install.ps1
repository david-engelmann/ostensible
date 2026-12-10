# Checksum-verifying Windows PowerShell installer for ostensible release zip archives.
[CmdletBinding()]
param(
    [string]$Version = $(if ($env:OSTENSIBLE_VERSION) { $env:OSTENSIBLE_VERSION } else { "latest" }),
    [string]$InstallDir = $(if ($env:OSTENSIBLE_INSTALL_DIR) { $env:OSTENSIBLE_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "ostensible\bin" })
)

$ErrorActionPreference = "Stop"
$Repo = "david-engelmann/ostensible"
$Bin = "ostensible"
$Target = "x86_64-pc-windows-msvc"

if ($Version -eq "latest") {
    $ApiUrl = if ($env:OSTENSIBLE_RELEASES_API) { $env:OSTENSIBLE_RELEASES_API } else { "https://api.github.com/repos/$Repo/releases/latest" }
    $Headers = @{ "User-Agent" = "ostensible-installer" }
    if ($env:GITHUB_TOKEN -and $ApiUrl -like "https://api.github.com/*") {
        $Headers["Authorization"] = "Bearer $($env:GITHUB_TOKEN)"
    }
    $Release = Invoke-RestMethod -Uri $ApiUrl -Headers $Headers
    $Tag = $Release.tag_name
} elseif ($Version.StartsWith("v")) {
    $Tag = $Version
} else {
    $Tag = "v$Version"
}

if ([string]::IsNullOrWhiteSpace($Tag) -or $Tag -notmatch "^v[A-Za-z0-9._+-]+$") {
    throw "ostensible install error, invalid release tag '$Tag'"
}

$Archive = "$Bin-$Tag-$Target.zip"
$BaseUrl = if ($env:OSTENSIBLE_RELEASE_BASE_URL) { $env:OSTENSIBLE_RELEASE_BASE_URL } else { "https://github.com/$Repo/releases/download/$Tag" }
$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("ostensible-install-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TmpDir | Out-Null

try {
    $ArchivePath = Join-Path $TmpDir $Archive
    $ChecksumPath = Join-Path $TmpDir "$Archive.sha256"

    Invoke-WebRequest -Uri "$BaseUrl/$Archive" -OutFile $ArchivePath -UseBasicParsing
    Invoke-WebRequest -Uri "$BaseUrl/$Archive.sha256" -OutFile $ChecksumPath -UseBasicParsing

    $ExpectedLine = (Get-Content -Path $ChecksumPath -TotalCount 1).Trim()
    $Expected = ($ExpectedLine -split "\s+")[0].ToLowerInvariant()
    if ([string]::IsNullOrWhiteSpace($Expected)) {
        throw "ostensible install error, checksum file $Archive.sha256 is empty"
    }

    $Actual = (Get-FileHash -Path $ArchivePath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($Expected -ne $Actual) {
        throw "ostensible install error, SHA-256 mismatch for $Archive (expected $Expected, got $Actual)"
    }

    $ExtractDir = Join-Path $TmpDir "extracted"
    Expand-Archive -Path $ArchivePath -DestinationPath $ExtractDir -Force

    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    Copy-Item -Path (Join-Path $ExtractDir "$Bin.exe") -Destination (Join-Path $InstallDir "$Bin.exe") -Force
    Write-Output "installed $Bin ($Tag, $Target) to $(Join-Path $InstallDir "$Bin.exe")"
} finally {
    if (Test-Path $TmpDir) {
        Remove-Item -Path $TmpDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}
