using Microsoft.UI.Xaml.Controls;

namespace WinUI3NorthStar.Pages;

public sealed partial class BasicInputSheet : UserControl
{
    public BasicInputSheet()
    {
        InitializeComponent();
        IndeterminateCheckBox.IsChecked = null;
    }
}
