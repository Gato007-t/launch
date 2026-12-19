"""Crate renames must not rename player data paths or the separate registry repo."""
from contextlib import redirect_stdout
import importlib.util
import io
from pathlib import Path
import shutil
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("rename_crate", Path(__file__).resolve().parents[1] / "tools/rename_crate.py")
rename = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rename)


class RenameCrateTests(unittest.TestCase):
    def test_manifest_and_crate_paths_change_without_touching_player_paths(self):
        source = '''[package]
name = "majestic-mods"
[dependencies]
majestic-mods = { path = "../majestic-mods" }
[dev-dependencies.majestic-mods]
path = "../crates/majestic-mods"
# Put files in majestic-mods/ and enable them in majestic-mods.txt.
'''
        expected = '''[package]
name = "majestic-mod-package"
[dependencies]
majestic-mod-package = { path = "../majestic-mod-package" }
[dev-dependencies.majestic-mod-package]
path = "../crates/majestic-mod-package"
# Put files in majestic-mods/ and enable them in majestic-mods.txt.
'''
        self.assertEqual(rename.rewrite("crates/majestic-mods/Cargo.toml", source), expected)
        self.assertEqual(rename.destination("crates/majestic-mods/tests/file.hmod"),
                         "crates/majestic-mod-package/tests/file.hmod")
        self.assertEqual(rename.destination("crates/majestic-mods-other/src/lib.rs"),
                         "crates/majestic-mods-other/src/lib.rs")
        self.assertEqual(rename.rewrite("crates/majestic-mod-registry/tests/submit.rs", '../majestic-mods/tests/index'),
                         '../majestic-mod-package/tests/index')

    def test_rust_library_identifiers_and_link_arguments_change(self):
        source = '''use majestic_mods::{Content, Side};
mod majestic_mods { fn fixture() {} }
let link = "majestic_mods={}";
let module = majestic_mods::Package;
fn majestic_mods_test_name() {}
let folder = "majestic-mods";
let registry = "https://github.com/Gato007-t/majestic-mods";
'''
        expected = '''use majestic_mod_package::{Content, Side};
mod majestic_mod_package { fn fixture() {} }
let link = "majestic_mod_package={}";
let module = majestic_mod_package::Package;
fn majestic_mods_test_name() {}
let folder = "majestic-mods";
let registry = "https://github.com/Gato007-t/majestic-mods";
'''
        self.assertEqual(rename.rewrite("launcher/src/native_mods/prebuilt.rs", source), expected)

    def test_generated_manifest_packages_do_not_rename_player_or_negative_strings(self):
        source = '''for name in [
    "majestic-mods",
] { let dependency = path_dep(&format!("../{name}")); }
let folder = "majestic-mods";
assert!(!dependencies.contains_key("majestic-mods"));
'''
        expected = '''for name in [
    "majestic-mod-package",
] { let dependency = path_dep(&format!("../{name}")); }
let folder = "majestic-mods";
assert!(!dependencies.contains_key("majestic-mods"));
'''
        self.assertEqual(rename.rewrite("launcher/src/native_mods/api.rs", source), expected)
        self.assertEqual(rename.rewrite("launcher/src/export.rs", source), source)

    @unittest.skipUnless(shutil.which("rustfmt"), "requires rustfmt")
    def test_verify_rejects_an_unchanged_file_that_still_needs_the_mapping(self):
        with TemporaryDirectory() as directory, patch.object(rename, "ROOT", Path(directory)):
            crate = rename.ROOT / rename.OLD_PATH
            crate.mkdir(parents=True)
            (crate / "Cargo.toml").write_text('[package]\nname = "majestic-mods"\n')
            consumer = rename.ROOT / "consumer.rs"
            consumer.write_text("use majestic_mods::Manifest;\n")
            rename.run("git", "init", "-q")
            rename.run("git", "add", "--", rename.OLD_PATH, "consumer.rs")
            rename.run("git", "-c", "user.name=Test", "-c", "user.email=test@example.invalid",
                       "commit", "-qm", "Baseline")
            rename.run("git", "mv", rename.OLD_PATH, rename.NEW_PATH)
            (rename.ROOT / rename.NEW_PATH / "Cargo.toml").write_text(
                '[package]\nname = "majestic-mod-package"\n', newline="\n")
            with self.assertRaisesRegex(AssertionError, "unexpected content change: consumer.rs"):
                rename.verify("HEAD")
            consumer.write_text("use majestic_mod_package::Manifest;\n", newline="\n")
            with redirect_stdout(io.StringIO()):
                rename.verify("HEAD")

    def test_book_filters_and_translations_obey_the_boundary(self):
        source = '{{#include ../../crates/majestic-mods/src/lib.rs}}\n(crates/majestic-mods)\ncrates/majestic-mods/**\n'
        expected = '{{#include ../../crates/majestic-mod-package/src/lib.rs}}\n(crates/majestic-mod-package)\ncrates/majestic-mod-package/**\n'
        self.assertEqual(rename.rewrite("docs/modding/src/reference.md", source), expected)
        translation = '{"native.mods": "In majestic-mods; internal type majestic_mods::Package"}'
        self.assertEqual(rename.rewrite("crates/majestic-client/assets/majestic/lang/en_us.json", translation), translation)
        self.assertEqual(rename.rewrite("roadmap/roadmap.toml", 'dev = "majestic-mods/native/"'),
                         'dev = "majestic-mods/native/"')


if __name__ == "__main__":
    unittest.main()
