using Microsoft.UI.Xaml.Controls;

namespace WinUI3NorthStar.Pages;

public sealed partial class CollectionsLayoutSheet : UserControl
{
    public CollectionsLayoutSheet()
    {
        InitializeComponent();
        ShowcaseListView.SelectedIndex = 1;
        InitializeTreeView();
    }

    private void InitializeTreeView()
    {
        var workNode = new TreeViewNode { Content = "Work Documents", IsExpanded = true };
        workNode.Children.Add(new TreeViewNode { Content = "XYZ Functional Spec" });
        workNode.Children.Add(new TreeViewNode { Content = "Feature Schedule" });

        var remodelNode = new TreeViewNode { Content = "Home Remodel", IsExpanded = true };
        remodelNode.Children.Add(new TreeViewNode { Content = "Contractor Contact Info" });
        remodelNode.Children.Add(new TreeViewNode { Content = "Paint Color Scheme" });

        var personalNode = new TreeViewNode { Content = "Personal Documents", IsExpanded = true };
        personalNode.Children.Add(remodelNode);

        ShowcaseTreeView.RootNodes.Add(workNode);
        ShowcaseTreeView.RootNodes.Add(personalNode);
    }
}
