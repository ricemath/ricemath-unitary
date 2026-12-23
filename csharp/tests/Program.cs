using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Unitary;
using RiceMath.Unitary.Tests;

int failures = 0;
void Run(string name, Action test)
{
    try
    {
        test();
        Console.WriteLine($"PASS {name}");
    }
    catch (Exception e)
    {
        failures++;
        Console.WriteLine($"FAIL {name}: {e.Message}" + (e is TestFailure ? string.Empty : " " + e.StackTrace?.Split((char)10)[0]));
    }
}

Run("coverage", Tests.Coverage);
Run("replay", Tests.Replay);
Run("errors", Tests.Errors);
Run("threads", Tests.Threads);
Run("example", Tests.Example);
return failures == 0 ? 0 : 1;
