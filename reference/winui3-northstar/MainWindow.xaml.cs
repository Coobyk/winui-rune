using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Media.Imaging;
using Windows.Graphics.Imaging;
using Windows.Storage;
using Windows.Storage.Streams;
using Windows.UI.ViewManagement;
using WinUI3NorthStar.Pages;

namespace WinUI3NorthStar;

public sealed partial class MainWindow : Window
{
    private readonly (string Key, Func<UIElement> Create)[] _sheets =
    [
        ("basic_input", () => new BasicInputSheet()),
        ("text_inputs", () => new TextInputsSheet()),
        ("navigation_status", () => new NavigationStatusSheet()),
        ("collections_layout", () => new CollectionsLayoutSheet()),
    ];

    private readonly string? _captureDirectory;
    private bool _captureStarted;

    public MainWindow()
    {
        InitializeComponent();

        ExtendsContentIntoTitleBar = true;
        SetTitleBar(AppTitleBar);
        AppWindow.SetIcon("Assets/AppIcon.ico");
        AppWindow.Resize(new Windows.Graphics.SizeInt32(2400, 1350));

        SheetHost.Content = new BasicInputSheet();
        _captureDirectory = GetCaptureDirectory(Environment.GetCommandLineArgs());

        if (_captureDirectory is not null)
        {
            Activated += MainWindow_Activated;
        }
    }

    private static string? GetCaptureDirectory(string[] args)
    {
        for (var i = 0; i < args.Length; i++)
        {
            if (string.Equals(args[i], "--capture", StringComparison.OrdinalIgnoreCase))
            {
                if (i + 1 < args.Length && !args[i + 1].StartsWith("--", StringComparison.Ordinal))
                {
                    return Path.GetFullPath(args[i + 1]);
                }

                return Path.GetFullPath("captures");
            }

            if (string.Equals(args[i], "--capture-dir", StringComparison.OrdinalIgnoreCase) && i + 1 < args.Length)
            {
                return Path.GetFullPath(args[i + 1]);
            }
        }

        return null;
    }

    private async void MainWindow_Activated(object sender, WindowActivatedEventArgs args)
    {
        if (_captureStarted || _captureDirectory is null)
        {
            return;
        }

        _captureStarted = true;

        try
        {
            Directory.CreateDirectory(_captureDirectory);
            WriteAccentRamp(Path.Combine(_captureDirectory, "accent-ramp.txt"));
            await Task.Delay(500);
            await CaptureAllSheetsAsync(_captureDirectory);
            File.WriteAllText(Path.Combine(_captureDirectory, "capture-complete.txt"), $"Captured {_sheets.Length * 2} sheets at {DateTimeOffset.Now:O}{Environment.NewLine}");
        }
        catch (Exception ex)
        {
            Directory.CreateDirectory(_captureDirectory);
            File.WriteAllText(Path.Combine(_captureDirectory, "capture-error.txt"), ex.ToString());
        }
        finally
        {
            Close();
        }
    }

    private async Task CaptureAllSheetsAsync(string outputDirectory)
    {
        foreach (var theme in new[] { ElementTheme.Light, ElementTheme.Dark })
        {
            CaptureSurface.RequestedTheme = theme;
            AppTitleBar.RequestedTheme = theme;

            foreach (var sheet in _sheets)
            {
                SheetHost.Content = sheet.Create();
                CaptureSurface.UpdateLayout();
                await Task.Delay(350);

                var themeName = theme == ElementTheme.Light ? "light" : "dark";
                var fileName = $"{sheet.Key}_{themeName}.png";
                await SaveElementAsPngAsync(CaptureSurface, outputDirectory, fileName);
                Console.WriteLine($"captured {fileName}");
            }
        }
    }

    private static void WriteAccentRamp(string path)
    {
        var settings = new UISettings();
        var colorTypes = new[]
        {
            UIColorType.Accent,
            UIColorType.AccentLight1,
            UIColorType.AccentLight2,
            UIColorType.AccentLight3,
            UIColorType.AccentDark1,
            UIColorType.AccentDark2,
            UIColorType.AccentDark3,
        };

        var lines = colorTypes.Select(colorType =>
        {
            var color = settings.GetColorValue(colorType);
            return $"{colorType}: #{color.A:X2}{color.R:X2}{color.G:X2}{color.B:X2}";
        });
        File.WriteAllLines(path, lines);
    }

    private static async Task SaveElementAsPngAsync(FrameworkElement element, string outputDirectory, string fileName)
    {
        var bitmap = new RenderTargetBitmap();
        await bitmap.RenderAsync(element);

        var pixelBuffer = await bitmap.GetPixelsAsync();
        var pixels = new byte[pixelBuffer.Length];
        using (var reader = DataReader.FromBuffer(pixelBuffer))
        {
            reader.ReadBytes(pixels);
        }

        var folder = await StorageFolder.GetFolderFromPathAsync(outputDirectory);
        var file = await folder.CreateFileAsync(fileName, CreationCollisionOption.ReplaceExisting);
        using var stream = await file.OpenAsync(FileAccessMode.ReadWrite);
        var encoder = await BitmapEncoder.CreateAsync(BitmapEncoder.PngEncoderId, stream);
        encoder.SetPixelData(
            BitmapPixelFormat.Bgra8,
            BitmapAlphaMode.Premultiplied,
            (uint)bitmap.PixelWidth,
            (uint)bitmap.PixelHeight,
            96,
            96,
            pixels);
        await encoder.FlushAsync();
    }
}
