"""Regression tests for unmeasured Graphviz nodes."""

from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest

SCRIPT = Path(__file__).resolve().parents[2] / "skills/rgf-architecture-diagram/scripts/review_svg.py"


class ReviewSvgTests(unittest.TestCase):
    def check_rejected(self, content, expected):
        with TemporaryDirectory() as directory:
            svg = Path(directory) / "diagram.svg"
            svg.write_text(f'<svg xmlns="http://www.w3.org/2000/svg">{content}</svg>')
            result = subprocess.run(
                [sys.executable, str(SCRIPT), str(svg)], capture_output=True, text=True, check=False
            )
        self.assertEqual(result.returncode, 1)
        self.assertIn(expected, result.stdout)

    def test_empty_diagram(self):
        self.check_rejected("", "no Graphviz nodes")

    def test_unknown_shape_among_valid_nodes(self):
        self.check_rejected(
            '<g class="node"><title>valid</title><ellipse cx="5" cy="5" rx="4" ry="4"/></g>'
            '<g class="node"><title>rounded</title><path d="M0,0 H10 V10 Z"/></g>',
            "node 'rounded' has no supported",
        )


if __name__ == "__main__":
    unittest.main()
