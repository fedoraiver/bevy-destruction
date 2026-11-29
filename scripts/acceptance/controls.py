"""Verify native keyboard and mouse controls on the rectangle scene."""

from dataclasses import replace
from http.client import HTTPException
import math

from bevy_acceptance import assert_that
from bevy_acceptance.brp import BrpError

from gameplay import LOWER_WALL, UPPER_LEFT_WALL, UPPER_RIGHT_WALL, fly, position
from runtime import (
    POSITION_TOLERANCE, TYPES, break_wall, camera_angles, camera_state, capture, facing,
    fire_projectile, launch_projectile, look_by, place_camera, resource, rows, snapshot, wait_for_building,
)
from smoke import front_faces


CASES = {
    "controls.wasd": "W, A, S and D move the camera in the expected directions and stop on release.",
    "controls.mouse_look": "Relative mouse motion turns the camera in yaw and pitch and can be reversed.",
    "controls.left_click": "The default tool removes a limited group of targeted chunks on left click.",
    "controls.sphere_tool": "2 selects the sphere, and left click launches one without removing chunks.",
    "controls.cube_tool": "3 selects the cube, and left click launches one without removing chunks.",
    "controls.recapture": "Selecting a tool and recapturing the cursor leave projectiles unchanged.",
    "controls.rapid_fire": "Consecutive left clicks launch and keep more than twelve projectiles in flight.",
    "controls.scene_keys": "F1 and F2 leave the active scene in place.",
    "controls.resume": "Esc pauses gameplay, and the Resume button returns to play.",
    "controls.reload": "Reload preserves the scene on error, loads another scene, and resets the same scene.",
    "controls.quit": "The Quit button closes the game successfully.",
}
VISIBILITY = "bevy_camera::visibility::Visibility"


def reset_rectangle(game, scenario):
    previous = snapshot(game)["building"]
    open_menu(game)
    click_menu(game, "Reload")
    observed = wait_for_building(game, scenario, previous)
    assert_that(observed["removed_chunks"] == 0 and observed["launched"] == 0,
                "The reloaded rectangle retained destruction or projectiles")


def named_ui(game, label, *components):
    matches = [
        row for row in rows(game, "name", *components)
        if row["components"][TYPES["name"]] == label
    ]
    assert_that(len(matches) <= 1, f"More than one UI entity named {label}")
    return matches[0] if matches else None


def ui_visible(game, name):
    node = named_ui(game, name, VISIBILITY)
    return node is not None and node["components"][VISIBILITY] == "Visible"


def menu_visible(game):
    return ui_visible(game, "Pause menu")


def open_menu(game):
    game.tap("Escape")
    game.wait(lambda: menu_visible(game), "the pause menu to open")


def click_menu(game, label):
    def position():
        row = named_ui(game, label, "computed_node", "ui_global_transform")
        if row:
            components = row["components"]
            if min(components[TYPES["computed_node"]]["size"]) > 0:
                return components[TYPES["ui_global_transform"]][-2:]
        return None

    game.click_at(game.wait(position, f"the {label} button layout"))


def reload_status(game):
    row = named_ui(game, "Reload status", "text")
    if not row:
        return ""
    text = row["components"][TYPES["text"]]
    return text[0] if isinstance(text, list) else text


def reload_case(game, scenario, evidence):
    original = evidence["original"] = break_wall(game, LOWER_WALL)["after"]
    open_menu(game)
    missing = "buildings/acceptance-missing.destruction.json"
    game.settings.write({**scenario.settings(), "scene": missing})
    click_menu(game, "Reload")
    evidence["failed_reload_message"] = game.wait(
        lambda: (message if (message := reload_status(game)).startswith("Asset could not load") else None),
        "a load failure to appear in the reload status",
    )
    failed = evidence["after_failure"] = snapshot(game)
    assert_that(menu_visible(game) and failed["building"] == original["building"]
                and failed["asset"] == original["asset"]
                and failed["removed_chunks"] == original["removed_chunks"],
                "A failed reload did not preserve the paused scene and its damage")

    game.settings.path.write_text("[demo_settings\n", encoding="utf-8")
    click_menu(game, "Reload")
    evidence["malformed_settings_message"] = game.wait(
        lambda: (message if (message := reload_status(game)).startswith("Invalid settings.toml") else None),
        "the settings parse error to appear in the reload status",
    )
    invalid = evidence["after_malformed_settings"] = snapshot(game)
    assert_that(menu_visible(game) and invalid["building"] == original["building"]
                and invalid["removed_chunks"] == original["removed_chunks"],
                "Malformed settings reset the paused scene")

    alternate = replace(scenario, scene="l_shape", asset=None)
    game.settings.write(alternate.settings())
    click_menu(game, "Reload")
    loaded = evidence["reloaded_scene"] = wait_for_building(game, alternate, original["building"])
    assert_that(not menu_visible(game) and loaded["removed_chunks"] == 0 and loaded["launched"] == 0,
                "Successful reload retained damage, projectiles or the pause menu")

    evidence["damage_before_reset"] = break_wall(game, front_faces(alternate)[0])
    open_menu(game)
    click_menu(game, "Reload")
    reset = evidence["reset_scene"] = wait_for_building(game, alternate, loaded["building"])
    assert_that(not menu_visible(game) and reset["removed_chunks"] == 0 and reset["launched"] == 0,
                "Reload of the same scene did not reset gameplay")


def exercise(game, scenario, options):
    with game.case("controls.wasd") as evidence:
        wait_for_building(game, scenario)
        for key in ("KeyW", "KeyA", "KeyS", "KeyD"):
            evidence[key] = fly(game, key)

    with game.case("controls.mouse_look") as evidence:
        before = camera_state(game)
        yaw, pitch = camera_angles(before)
        evidence["before"] = before
        evidence["turned"] = look_by(game, (125.0, -75.0))
        evidence["restored"] = look_by(game, (-125.0, 75.0))
        assert_that(facing(evidence["restored"], yaw, pitch), "Mouse motion did not restore the original aim")
        assert_that(math.dist(position(before), position(evidence["restored"])) <= POSITION_TOLERANCE,
                    "Mouse motion translated the camera")

    with game.case("controls.left_click") as evidence:
        evidence["screenshot"] = capture(game, "01-delete-tool.png")
        evidence.update(break_wall(game, LOWER_WALL))
        assert_that(evidence["after"]["launched"] == 0, "The default click also launched a projectile")

    with game.case("controls.sphere_tool") as evidence:
        reset_rectangle(game, scenario)
        evidence.update(launch_projectile(game, "sphere", UPPER_LEFT_WALL))
        assert_that(evidence["launched"]["removed_chunks"] == evidence["before"]["removed_chunks"],
                    "Firing a sphere also removed chunks")
        evidence["screenshot"] = capture(game, "02-sphere-tool.png")

    with game.case("controls.cube_tool") as evidence:
        evidence.update(launch_projectile(game, "cube", UPPER_RIGHT_WALL))
        assert_that(evidence["launched"]["removed_chunks"] == evidence["before"]["removed_chunks"],
                    "Firing a cube also removed chunks")
        evidence["screenshot"] = capture(game, "03-cube-tool.png")

    with game.case("controls.recapture") as evidence:
        before = evidence["before"] = snapshot(game)
        game.tap("Digit2")
        game.tap("Tab")
        game.wait(lambda: not ui_visible(game, "Crosshair"), "Tab to release the cursor")
        with game.hold_button("Left"):
            pass
        game.wait(lambda: ui_visible(game, "Crosshair"), "the click to recapture the cursor")
        after = evidence["after"] = snapshot(game)
        assert_that(after["launched"] == before["launched"], "Selecting or recapturing fired a projectile")
        assert_that(after["removed_chunks"] == before["removed_chunks"], "Recapturing removed wall chunks")

    with game.case("controls.rapid_fire") as evidence:
        reset_rectangle(game, scenario)
        place_camera(game, (4.0, 30.0, 8.0), (4.0, 50.0, 6.0))
        initial = previous = resource(game, "impact_stats")["launched"]
        for shots in range(1, 15):
            fire_projectile(game, "sphere" if shots % 2 else "cube")
            launched = game.wait(
                lambda: observed if (observed := resource(game, "impact_stats")["launched"]) > previous else None,
                f"consecutive shot {shots} to launch",
            )
            assert_that(launched == previous + 1, f"Shot {shots} did not launch exactly one projectile")
            previous = launched
        evidence["consecutive_shots"] = previous - initial
        active = evidence["active_projectiles"] = len(rows(game, with_=("projectile",)))
        assert_that(active > 12, f"Only {active} projectiles survived the rapid-fire sequence")

    with game.case("controls.scene_keys") as evidence:
        initial = snapshot(game)
        for key in ("F1", "F2"):
            game.tap(key)
            observed = evidence[key] = snapshot(game)
            assert_that(observed["building"] == initial["building"] and observed["asset"] == initial["asset"],
                        f"{key} changed the active scene")

    with game.case("controls.resume") as evidence:
        open_menu(game)
        paused = evidence["paused"] = resource(game, "time")
        assert_that(paused["context"]["paused"], "Opening the pause menu did not freeze virtual time")
        camera = camera_state(game)
        with game.hold_key("KeyW"):
            held = camera_state(game)
        assert_that(held["translation"] == camera["translation"], "The camera moved while paused")
        click_menu(game, "Resume")
        game.wait(lambda: not menu_visible(game), "the Resume button to close the pause menu")
        resumed = evidence["resumed"] = resource(game, "time")
        assert_that(not resumed["context"]["paused"], "Resume left virtual time paused")
        open_menu(game)
        game.tap("Escape")
        game.wait(lambda: not menu_visible(game), "Escape to close the pause menu")

    with game.case("controls.reload") as evidence:
        game.tap("Digit1")
        reload_case(game, scenario, evidence)

    with game.case("controls.quit") as evidence:
        open_menu(game)
        try:
            click_menu(game, "Quit")
        except (BrpError, OSError, HTTPException):
            # The process may exit before the driver verifies button release.
            if game.process.poll() != 0:
                raise
        code = evidence["exit_code"] = game.process.wait(timeout=15)
        assert_that(code == 0, f"The Quit button exited with code {code}")


if __name__ == "__main__":
    from run import main

    raise SystemExit(main("controls"))
