using Microsoft.UI.Xaml.Controls;

namespace WinUI3NorthStar.Pages;

public sealed partial class NavigationStatusSheet : UserControl
{
    public NavigationStatusSheet()
    {
        InitializeComponent();
        ShowcaseNavigationView.SelectedItem = HomeNavigationItem;
        ShowcaseBreadcrumbBar.ItemsSource = new[] { "Home", "Library", "WinUI", "Controls" };
        ShowcaseSelectorBar.SelectedItem = RecentSelectorItem;
    }
}
