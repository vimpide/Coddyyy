import io
import unittest
from contextlib import redirect_stdout

from coddyy.cli import main


class CliTests(unittest.TestCase):
    def test_no_command_prints_help(self) -> None:
        output = io.StringIO()
        with redirect_stdout(output):
            result = main([])
        self.assertEqual(result, 0)
        self.assertIn("A free, local CLI coding assistant.", output.getvalue())

    def test_placeholder_command(self) -> None:
        output = io.StringIO()
        with redirect_stdout(output):
            result = main(["edit"])
        self.assertEqual(result, 1)
        self.assertIn("edit: coming soon", output.getvalue())


if __name__ == "__main__":
    unittest.main()
