using System.Reflection;
using Microsoft.VisualStudio.TestTools.UnitTesting;

[assembly: DoNotParallelize]

namespace Langflip.Accessibility;

[TestClass]
public sealed class Coverage
{
    private static readonly AuditInventory Inventory = new();

    [AssemblyInitialize]
    public static void Discover(TestContext context)
    {
        var suites = typeof(Coverage).Assembly.GetTypes()
            .Where(type => type.IsDefined(typeof(TestClassAttribute)) &&
                type.GetMethods().Any(method => method.IsDefined(typeof(TestMethodAttribute)))).ToArray();
        Assert.IsNotEmpty(suites, "No native suites were discovered");
        foreach (var suite in suites)
        {
            var audits = suite.GetMethods().Where(method => method.Name == "IsAccessible" &&
                method.IsDefined(typeof(TestMethodAttribute))).ToArray();
            Assert.HasCount(1, audits, $"{suite.Name} needs one independent IsAccessible audit");
            Assert.AreEqual(typeof(Task), audits[0].ReturnType, "The native audit must be asynchronous");
            Assert.IsFalse(suite.IsDefined(typeof(IgnoreAttribute)) || audits[0].IsDefined(typeof(IgnoreAttribute)),
                "A skipped native audit is not coverage");
            var sources = audits[0].GetCustomAttributes().OfType<ITestDataSource>().ToArray();
            if (sources.Length == 0) Inventory.Expect(suite.FullName!, []);
            foreach (var source in sources)
            {
                Assert.IsFalse(source is ITestDataSourceIgnoreCapability skipped &&
                    !string.IsNullOrEmpty(skipped.IgnoreMessage), "A skipped matrix is not coverage");
                var rows = source.GetData(audits[0]).ToArray();
                Assert.IsNotEmpty(rows, "A native matrix has no cases");
                foreach (var row in rows) Inventory.Expect(suite.FullName!, row);
            }
        }
    }

    internal static void Complete(TestContext context, params object[] data) =>
        Inventory.Complete(context.FullyQualifiedTestClassName, data);

    [AssemblyCleanup]
    public static void Check() => Inventory.RequireComplete();
}
