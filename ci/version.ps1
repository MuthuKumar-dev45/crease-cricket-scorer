$ErrorActionPreference='Stop'
Set-Location "$PSScriptRoot/.."
$path='android/AndroidManifest.xml'
$xml=Get-Content $path -Raw
$base=[regex]::Match($xml,'android:versionName="(\d+\.\d+\.\d+)"').Groups[1].Value
$baseCode=[int][regex]::Match($xml,'android:versionCode="(\d+)"').Groups[1].Value
if (!$base -or !$baseCode) { throw 'Expected a numeric Android version' }

# A new manifest version starts a release series. Later merges advance its patch.
$start=git log -1 --first-parent --format=%H -G 'android:versionName=' -- $path
if (!$start) { throw 'No release baseline found' }
$patches=git rev-list --first-parent --count "$start..HEAD"
if ($LASTEXITCODE) { throw 'Cannot read version history' }
$v=[version]$base
$version="$($v.Major).$($v.Minor).$($v.Build+[int]$patches)"
$steps=git rev-list --first-parent --count 'v1.1.0..HEAD'
if ($LASTEXITCODE) { throw 'Missing v1.1.0 baseline' }
$code=[Math]::Max($baseCode,4+[int]$steps)
$prior=git tag --merged HEAD --list 'v*' | Where-Object { $_ -match '^v\d+\.\d+\.\d+$' }
foreach ($tag in $prior) {
    if ([version]$tag.Substring(1) -ge [version]$version -and (git rev-list -1 $tag) -ne (git rev-parse HEAD)) {
        throw "Version $version is already covered by $tag. Bump the manifest version."
    }
}
$xml=$xml.Replace("versionName=`"$base`"","versionName=`"$version`"").Replace("versionCode=`"$baseCode`"","versionCode=`"$code`"")
[IO.File]::WriteAllText("$PWD/$path",$xml)
$app="$PWD/src/app.rs"
[IO.File]::WriteAllText($app,[IO.File]::ReadAllText($app).Replace("Crease · $base","Crease · $version"))
"version=$version" >> $env:GITHUB_OUTPUT
"code=$code" >> $env:GITHUB_OUTPUT
Write-Host "Crease $version ($code)"
