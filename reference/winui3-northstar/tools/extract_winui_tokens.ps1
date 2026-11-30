param(
    [string]$PackageVersion = "1.8.260803003",
    [string]$OutputPath = (Join-Path $PSScriptRoot "extracted_winui_tokens.json")
)

$genericXaml = Join-Path $env:USERPROFILE ".nuget\packages\microsoft.windowsappsdk.winui\$PackageVersion\lib\net6.0-windows10.0.17763.0\Microsoft.WinUI\Themes\generic.xaml"
if (-not (Test-Path $genericXaml)) {
    throw "generic.xaml not found: $genericXaml"
}

[xml]$doc = Get-Content $genericXaml -Raw
$xns = "http://schemas.microsoft.com/winfx/2006/xaml"
$colorPattern = '^(TextFillColor|AccentTextFillColor|TextOnAccentFillColor|TextOnAccentAAFillColor|ControlFillColor|ControlStrongFillColor|ControlSolidFillColor|SubtleFillColor|ControlAltFillColor|ControlOnImageFillColor|AccentFillColor|AccentAAFillColor|ControlAAFillColor|ControlStrokeColor|ControlStrongStrokeColor|ControlAAStrokeColor|CardStrokeColor|SurfaceStrokeColor|DividerStrokeColor|FocusStrokeColor|CardBackgroundFillColor|SmokeFillColor|LayerFillColor|LayerOnAcrylicFillColor|LayerOnAccentAcrylicFillColor|LayerOnMicaBaseAltFillColor|SolidBackgroundFillColor|SystemFillColor)'

function Get-XKey([System.Xml.XmlNode]$Node) {
    return $Node.GetAttribute("Key", $xns)
}

function Add-ResourceValue([System.Collections.Specialized.OrderedDictionary]$Target, [System.Xml.XmlNode]$Node) {
    $key = Get-XKey $Node
    if ([string]::IsNullOrEmpty($key)) { return }
    $Target[$key] = [ordered]@{
        type = $Node.LocalName
        value = $Node.InnerText.Trim()
    }
}

$themeNode = $doc.DocumentElement.ChildNodes | Where-Object { $_.LocalName -eq "ResourceDictionary.ThemeDictionaries" } | Select-Object -First 1
$themes = [ordered]@{}
foreach ($themeDictionary in $themeNode.ChildNodes) {
    if ($themeDictionary.NodeType -ne "Element") { continue }
    $themeKey = Get-XKey $themeDictionary
    $colors = [ordered]@{}
    foreach ($child in $themeDictionary.ChildNodes) {
        if ($child.NodeType -ne "Element" -or $child.LocalName -ne "Color") { continue }
        $key = Get-XKey $child
        if ($key -match $colorPattern) {
            $colors[$key] = $child.InnerText.Trim()
        }
    }
    $themes[$themeKey] = $colors
}

$globalResources = [ordered]@{}
foreach ($child in $doc.DocumentElement.ChildNodes) {
    if ($child.NodeType -ne "Element") { continue }
    if ($child.LocalName -in @("Double", "String", "Boolean", "Thickness", "CornerRadius", "FontFamily", "TextTrimming")) {
        Add-ResourceValue $globalResources $child
    }
}

$result = [ordered]@{
    source = $genericXaml
    packageVersion = $PackageVersion
    note = "Theme dictionary 'Default' is the dark Fluent theme in this generic.xaml; Light is explicit. HighContrast contains placeholder color literals whose effective values resolve through SystemColor*Color theme resources."
    themeColors = $themes
    globalScalarResources = $globalResources
}

$result | ConvertTo-Json -Depth 8 | Set-Content -Path $OutputPath -Encoding utf8
Write-Host "Wrote $OutputPath"
