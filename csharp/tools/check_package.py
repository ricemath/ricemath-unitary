"""Check the metadata and the files of a RiceMath.Unitary .nupkg against Cargo.toml.

Usage: check_package.py <package.nupkg> <Cargo.toml> <runtime id>...
Standard library only.
"""
import re
import sys
import zipfile


def main(argv):
    pkg, cargo, rids = argv[1], argv[2], argv[3:]
    with open(cargo, encoding="utf-8") as f:
        version = re.search(r'^version = "([^"]+)"', f.read(), re.M).group(1)
    z = zipfile.ZipFile(pkg)
    names = z.namelist()
    nuspec = z.read([n for n in names if n.endswith(".nuspec")][0]).decode("utf-8")
    errors = []

    def field(tag):
        m = re.search(r"<%s[^>]*>([^<]*)</%s>" % (tag, tag), nuspec)
        return m.group(1) if m else None

    if field("id") != "RiceMath.Unitary":
        errors.append("id is %r" % field("id"))
    if field("version") != version:
        errors.append("version %r differs from Cargo.toml %r" % (field("version"), version))
    lic = re.search(r"<license[^>]*>([^<]*)</license>", nuspec)
    if not lic or lic.group(1) != "MIT OR Apache-2.0":
        errors.append("licence missing or wrong")
    if field("readme") != "README.md" or "README.md" not in names:
        errors.append("readme missing")
    if not re.search(r"<repository[^>]*url=\"https://github.com/ricemath/ricemath-unitary\"", nuspec):
        errors.append("repository url missing")
    if (field("projectUrl") or "").rstrip("/") != "https://ricemath.com":
        errors.append("project url missing")
    if "<dependency " in nuspec:
        errors.append("package has a dependency")
    if "lib/net10.0/RiceMath.Unitary.xml" not in names:
        errors.append("XML documentation missing")
    for rid in rids:
        if not any(n.startswith("runtimes/%s/native/" % rid) and not n.endswith("/") for n in names):
            errors.append("no native library for " + rid)
    if errors:
        print("PACKAGE CHECK FAILED: " + "; ".join(errors))
        return 1
    print("package ok: RiceMath.Unitary " + version)
    return 0


sys.exit(main(sys.argv))
