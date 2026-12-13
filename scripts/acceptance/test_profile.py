"""Check the offscreen profiler's frame window and command-line selection."""

from contextlib import redirect_stderr
from io import StringIO
import math
import unittest

from profile import frame_summary
from run import parse_args, scenarios


class FrameProfileTests(unittest.TestCase):
    def test_warmup_excluded_and_long_frames_not_clamped(self):
        profile = {"frames": 102, "recent_ms": [999, 999, *range(1, 100), 400]}
        summary = frame_summary(2, profile)
        self.assertEqual(summary["samples"], 100)
        self.assertEqual(summary["average_ms"], 53.5)
        self.assertEqual(summary["median_ms"], 50.5)
        self.assertEqual(summary["p95_ms"], 95)
        self.assertEqual(summary["p99_ms"], 99)
        self.assertEqual(summary["maximum_ms"], 400)

    def test_wrapped_history_preserves_only_requested_frames(self):
        profile = {"frames": 10, "recent_ms": [9, 10, 7, 8]}
        self.assertEqual(frame_summary(7, profile)["average_ms"], 9)
        self.assertEqual(frame_summary(6, profile)["average_ms"], 8.5)
        for start in (5, 10):
            with self.assertRaises(AssertionError):
                frame_summary(start, profile)

    def test_invalid_deltas_are_rejected(self):
        for invalid in (0, -1, math.inf, math.nan):
            with self.assertRaises(AssertionError):
                frame_summary(0, {"frames": 1, "recent_ms": [invalid]})

    def test_profile_options_keep_the_damage_fixture_on_rectangle(self):
        self.assertEqual(scenarios(parse_args("profile", []))[0].scene, "rectangle")
        self.assertEqual(scenarios(parse_args(argv=["profile", "--scene", "bridge"]))[0].scene, "bridge")
        self.assertTrue(parse_args("profile", ["--damage"]).damage)
        self.assertTrue(parse_args("profile", ["--collapse"]).collapse)
        for argv in (
            ["smoke", "--damage"],
            ["profile", "--scene", "courtyard", "--damage"],
            ["profile", "--scene", "bridge", "--collapse"],
            ["profile", "--damage", "--collapse"],
            ["collapse", "--collapse"],
        ):
            with self.assertRaises(SystemExit), redirect_stderr(StringIO()):
                parse_args(argv=argv)


if __name__ == "__main__":
    unittest.main()
