use bevy::{picking::Pickable, prelude::*};

use super::Tool;

const ICON_INK: Color = Color::srgb(0.88, 0.92, 0.96);
const SLOT_SIZE: f32 = 58.0;

#[derive(Component)]
pub(super) struct ToolbarSlot {
    tool: Tool,
}

pub(super) fn spawn_toolbar(mut commands: Commands) {
    commands
        .spawn_scene(bsn! {
            Name::new("Tool toolbar")
            Node {
                position_type: PositionType::Absolute,
                left: px(22.0), bottom: px(18.0), column_gap: px(8.0),
            }
            Pickable::IGNORE
        })
        .with_children(|toolbar| {
            for (index, tool) in Tool::ALL.into_iter().enumerate() {
                let name = match tool {
                    Tool::Remove => "Remove fragment",
                    Tool::SteelBall => "Launch steel ball",
                    Tool::RigidCube => "Launch rigid cube",
                };
                let (border, fill) = slot_colors(tool == Tool::default());
                toolbar
                    .spawn((
                        Name::new(format!("{name} shortcut")),
                        Pickable::IGNORE,
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: px(5.0),
                            ..default()
                        },
                    ))
                    .with_children(|shortcut| {
                        shortcut
                            .spawn((
                                Name::new(name),
                                ToolbarSlot { tool },
                                Pickable::IGNORE,
                                Node {
                                    width: px(SLOT_SIZE),
                                    height: px(SLOT_SIZE),
                                    border: UiRect::all(px(2.0)),
                                    border_radius: BorderRadius::all(px(5.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BorderColor::all(border),
                                BackgroundColor(fill),
                            ))
                            .with_children(|slot| spawn_icon(slot, tool));
                        shortcut.spawn((
                            Name::new(format!("{name} key label")),
                            Pickable::IGNORE,
                            Text::new((index + 1).to_string()),
                            TextFont::from_font_size(15.0),
                            TextColor(ICON_INK),
                            BackgroundColor(Color::srgba(0.055, 0.07, 0.09, 0.92)),
                            Node {
                                padding: UiRect::axes(px(7.0), px(1.0)),
                                border_radius: BorderRadius::all(px(4.0)),
                                ..default()
                            },
                        ));
                    });
            }
        });
}

pub(super) fn update_toolbar(
    tool: Res<Tool>,
    mut slots: Query<(&ToolbarSlot, &mut BorderColor, &mut BackgroundColor)>,
) {
    if tool.is_changed() {
        for (slot, mut border, mut fill) in &mut slots {
            let (edge_color, fill_color) = slot_colors(slot.tool == *tool);
            border.set_all(edge_color);
            fill.0 = fill_color;
        }
    }
}

fn slot_colors(selected: bool) -> (Color, Color) {
    if selected {
        (
            Color::srgb(1.0, 0.74, 0.36),
            Color::srgba(0.31, 0.20, 0.10, 0.96),
        )
    } else {
        (
            Color::srgb(0.38, 0.44, 0.51),
            Color::srgba(0.055, 0.07, 0.09, 0.88),
        )
    }
}

fn spawn_icon(slot: &mut ChildSpawnerCommands, tool: Tool) {
    slot.spawn((
        Name::new("Tool icon"),
        Pickable::IGNORE,
        Node {
            width: px(30.0),
            height: px(30.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
    ))
    .with_children(|icon| match tool {
        Tool::Remove => {
            spawn_strokes(
                icon,
                [
                    (4., 5.),
                    (18., 3.),
                    (27., 8.),
                    (26., 24.),
                    (8., 28.),
                    (3., 21.),
                    (4., 5.),
                ],
            );
            spawn_strokes(
                icon,
                [(18., 3.), (12., 12.), (18., 16.), (12., 21.), (13., 27.)],
            );
            spawn_strokes(icon, [(12., 12.), (4., 15.)]);
        }
        Tool::SteelBall => {
            icon.spawn((
                Name::new("Steel ball silhouette"),
                Pickable::IGNORE,
                Node {
                    width: px(25.0),
                    height: px(25.0),
                    border: UiRect::all(px(2.0)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BorderColor::all(ICON_INK),
                BackgroundColor(Color::srgb(0.31, 0.38, 0.46)),
            ))
            .with_child((
                Name::new("Steel ball reflection"),
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(4.0),
                    top: px(4.0),
                    width: px(7.0),
                    height: px(3.0),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                UiTransform::from_rotation(Rot2::degrees(-42.0)),
                BackgroundColor(ICON_INK),
            ));
        }
        Tool::RigidCube => {
            spawn_strokes(
                icon,
                [
                    (15., 2.),
                    (28., 9.),
                    (28., 22.),
                    (15., 29.),
                    (2., 22.),
                    (2., 9.),
                    (15., 2.),
                ],
            );
            spawn_strokes(icon, [(2., 9.), (15., 16.), (28., 9.)]);
            spawn_strokes(icon, [(15., 16.), (15., 29.)]);
        }
    });
}

fn spawn_strokes<const N: usize>(icon: &mut ChildSpawnerCommands, path: [(f32, f32); N]) {
    let thickness = 2.25;
    for segment in path.windows(2) {
        let start = Vec2::from(segment[0]);
        let end = Vec2::from(segment[1]);
        let center = (start + end) * 0.5;
        let span = end - start;
        let length = span.length() + thickness;
        icon.spawn((
            Name::new("Tool icon stroke"),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(center.x - length * 0.5),
                top: px(center.y - thickness * 0.5),
                width: px(length),
                height: px(thickness),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            UiTransform::from_rotation(Rot2::radians(span.y.atan2(span.x))),
            BackgroundColor(ICON_INK),
        ));
    }
}
