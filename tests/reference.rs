use std::fs;

use bevy::prelude::*;
use bevy_ecs::system::RunSystemOnce;
use moonshine_save::prelude::*;

const SAVE_PATH: &str = "test_reference.ron";

#[derive(Bundle)]
struct FooBundle {
    bar: FooBar,
    save: Save,
}

#[derive(Bundle, Default)]
struct BarBundle {
    bar: Bar,
    save: Save,
}

/// Marker
#[derive(Component, Default, Reflect)]
#[reflect(Component)]
#[require(Save)]
struct Bar;

/// Component Reference to an Entity
#[derive(Component, MapEntities, Reflect)]
#[reflect(Component, MapEntities)]
struct FooBar(#[entities] Entity);

/// Resource Reference to an Entity
#[derive(Resource, MapEntities, Reflect)]
#[reflect(Resource, MapEntities)]
struct BarRes(#[entities] Entity);

/// Resource Reference to an Entity with manual `MapEntities` implementation.
#[derive(Resource, Reflect)]
#[reflect(Resource, MapEntities)]
#[component(map_entities)] // [!] Bevy 0.20 does not support #[entities] on Resources with custom `MapEntities` impl
struct BarResManual(Entity);

impl MapEntities for BarResManual {
    fn map_entities<M: EntityMapper>(&mut self, entity_mapper: &mut M) {
        self.0.map_entities(entity_mapper);
    }
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app
}

#[test]
fn main() {
    {
        let mut app = app();
        app.add_observer(save_on_default_event);

        let bar = app
            .world_mut()
            .run_system_once(|mut commands: Commands| {
                // Spawn some entities
                let bar = commands.spawn(BarBundle::default()).id();
                commands.insert_resource(BarRes(bar));
                commands.insert_resource(BarResManual(bar));
                commands.spawn(FooBundle {
                    bar: FooBar(bar),
                    save: Save,
                });

                // Save
                commands.trigger_save(
                    SaveWorld::default_into_file(SAVE_PATH)
                        .include_resource::<BarRes>()
                        .include_resource::<BarResManual>(),
                );

                bar
            })
            .unwrap();

        // Check pre-conditions
        let world = app.world_mut();
        assert_eq!(world.query::<&FooBar>().single(world).unwrap().0, bar);
        assert_eq!(world.resource::<BarRes>().0, bar);
        assert_eq!(world.resource::<BarResManual>().0, bar);
        assert!(world.entity(bar).contains::<Save>());

        // Ensure file was written to disk
        assert!(fs::read(SAVE_PATH).is_ok());
    }

    {
        let mut app = app();
        app.add_observer(load_on_default_event);

        let _ = app.world_mut().run_system_once(|mut commands: Commands| {
            // Spawn an entity to offset indices
            commands.spawn_empty();

            // Load
            commands.trigger_load(LoadWorld::default_from_file(SAVE_PATH));
        });

        let world = app.world_mut();
        let bar = world
            .query_filtered::<Entity, With<Bar>>()
            .single(world)
            .unwrap();

        assert_eq!(world.query::<&FooBar>().single(world).unwrap().0, bar);
        assert_eq!(world.resource::<BarRes>().0, bar);
        assert_eq!(world.resource::<BarResManual>().0, bar);
        assert!(world.entity(bar).contains::<Save>());

        fs::remove_file(SAVE_PATH).unwrap();
    }
}
