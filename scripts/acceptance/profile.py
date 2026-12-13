"""Sample native frame durations from the continuously running offscreen game."""

from contextlib import nullcontext
import math
from statistics import fmean, median
import time

import psutil
from bevy_acceptance import assert_that

from collapse import select_support
from gameplay import FIXTURE_CAMERA, LOWER_WALL
from physics_fixture import IMPACTS, STRESS, building_geometry, component, cut, load_manifest, paused_physics
from runtime import place_camera, resource, rows, wait_for_building


CASES = {
    "profile": "Measure consecutive real frame intervals and process CPU time after warmup.",
}
FRAME_PROFILE = "bevy_destruction_acceptance::FrameProfile"
WARMUP_FRAMES = 120
SAMPLE_SECONDS = 3.0


def cpu_seconds(process):
    times = process.cpu_times()
    return times.user + times.system


def frame_summary(start_frame, profile):
    recent = profile["recent_ms"]
    count = profile["frames"] - start_frame
    assert_that(0 < count <= len(recent), f"Missing or overwritten frame history ({count} frames)")
    frames = sorted(recent[index % len(recent)] for index in range(start_frame, profile["frames"]))
    assert_that(all(math.isfinite(ms) and ms > 0 for ms in frames), "Invalid frame duration")
    return {
        "samples": count,
        "average_ms": fmean(frames),
        "median_ms": median(frames),
        "p95_ms": frames[math.ceil(count * 0.95) - 1],
        "p99_ms": frames[math.ceil(count * 0.99) - 1],
        "maximum_ms": frames[-1],
    }


def exercise(game, scenario, options):
    with game.case("profile") as evidence:
        evidence["workload"] = "collapse" if options.collapse else "damage" if options.damage else "idle"
        evidence["initial"] = wait_for_building(game, scenario)
        if options.damage:
            evidence["fixture"] = place_camera(game, FIXTURE_CAMERA, LOWER_WALL)
        target = game.resource(FRAME_PROFILE)["frames"] + WARMUP_FRAMES
        game.wait(lambda: game.resource(FRAME_PROFILE)["frames"] >= target, "pipeline warmup")
        process = psutil.Process(game.pid)
        root = evidence["initial"]["building"]
        # Preparing a support cut takes many BRP writes. Start timing just before
        # unpausing, so only the resulting rebuild and simulation enter the sample.
        with paused_physics(game) if options.collapse else nullcontext():
            if options.collapse:
                manifest = load_manifest(scenario)
                building = building_geometry(game, root, manifest)
                path, support_ids, _ = select_support(manifest)
                cut(game, root, building, manifest, removed=support_ids)
                evidence["retained_support_path"] = path
                evidence["removed_ids"] = sorted(support_ids)
            first = game.resource(FRAME_PROFILE)["frames"]
            cpu_start = cpu_seconds(process)
            start = time.monotonic()
        if options.damage:
            with game.hold_button("Left"):
                pass
        # No BRP reads during the sample. Keep long frames, including the destruction step.
        time.sleep(max(0.0, SAMPLE_SECONDS - (time.monotonic() - start)))
        profile = game.resource(FRAME_PROFILE)
        elapsed = time.monotonic() - start
        cpu = cpu_seconds(process) - cpu_start
        summary = frame_summary(first, profile)
        evidence.update(
            sample_wall_seconds=elapsed,
            offscreen_fps=1000.0 / summary["average_ms"],
            cpu_ms_per_frame=cpu * 1000 / summary["samples"],
            wall_frame=summary,
        )
        if options.damage or options.collapse:
            removed = len(rows(game, with_=("removed_chunk",))) - evidence["initial"]["removed_chunks"]
            assert_that(removed > 0, "The profile fixture did not remove any chunks")
            evidence["removed_chunks"] = removed
            evidence["vfx"] = resource(game, "vfx_stats")
            evidence["details"] = resource(game, "detail_stats")
        if options.collapse:
            assert_that(removed == len(evidence["removed_ids"]), "Unexpected support removal count")
            evidence["overload_breaks"] = component(game, root, STRESS)["broken_total"]
            evidence["impacts"] = game.resource(IMPACTS)
            assert_that(evidence["overload_breaks"] > 0, "The retained support did not fail")


if __name__ == "__main__":
    from run import main

    raise SystemExit(main("profile"))
