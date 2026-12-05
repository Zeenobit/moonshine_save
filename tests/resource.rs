use std::fs;

use bevy::prelude::*;
use bevy_ecs::system::RunSystemOnce;
use moonshine_save::prelude::*;

const SAVE_PATH: &str = "test_resource.ron";
const ENTITY_SAVE_PATH: &str = "test_resource_entity_mapping.ron";
const ENTITY_SAVE_PATH2: &str = "test_resource_entity2_mapping.ron";

#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
struct Foo;

fn app() -> App {
    let mut app = App::new();
    app.register_type::<Foo>()
        .add_plugins((MinimalPlugins, AssetPlugin::default()));
    app
}

#[test]
fn main() {
    {
        let mut app = app();
        app.add_observer(save_on_default_event);

        app.insert_resource(Foo);
        let _ = app.world_mut().run_system_once(|mut commands: Commands| {
            commands
                .trigger_save(SaveWorld::default_into_file(SAVE_PATH).include_resource::<Foo>());
        });

        // Check pre-conditions
        assert!(app.world().contains_resource::<Foo>());

        // Ensure file was written to disk
        assert!(fs::read(SAVE_PATH).is_ok());
    }

    {
        let mut app = app();
        app.add_observer(load_on_default_event);

        let _ = app.world_mut().run_system_once(|mut commands: Commands| {
            commands.trigger_load(LoadWorld::default_from_file(SAVE_PATH));
        });

        assert!(app.world().contains_resource::<Foo>());

        fs::remove_file(SAVE_PATH).unwrap();
    }
}

#[derive(Component, Reflect)]
#[reflect(Component)]
struct SavedTarget;

#[derive(Resource, Reflect, MapEntities)]
#[reflect(Resource, MapEntities)]
struct EntityReference(#[entities] Entity);

#[test]
fn resource_entity_reference_is_remapped() {
    let saved_target;
    {
        let mut app = app();
        app.add_observer(save_on_default_event);
        app.register_type::<SavedTarget>()
            .register_type::<EntityReference>();

        saved_target = app.world_mut().spawn((SavedTarget, Save)).id();
        app.insert_resource(EntityReference(saved_target));
        let _ = app.world_mut().run_system_once(|mut commands: Commands| {
            commands.trigger_save(
                SaveWorld::default_into_file(ENTITY_SAVE_PATH)
                    .include_resource::<EntityReference>(),
            );
        });
    }

    {
        let mut app = app();
        app.add_observer(load_on_default_event);
        app.register_type::<SavedTarget>()
            .register_type::<EntityReference>();

        for _ in 0..=saved_target.index_u32() {
            app.world_mut().spawn_empty();
        }

        let _ = app.world_mut().run_system_once(|mut commands: Commands| {
            commands.trigger_load(LoadWorld::default_from_file(ENTITY_SAVE_PATH));
        });

        let world = app.world_mut();
        let mut query = world.query_filtered::<Entity, With<SavedTarget>>();
        let loaded_target = query.iter(world).next().unwrap();
        let resource_target = world.resource::<EntityReference>().0;

        assert_ne!(saved_target, loaded_target);
        assert_eq!(resource_target, loaded_target);
        fs::remove_file(ENTITY_SAVE_PATH).unwrap();
    }
}

#[derive(Resource, Reflect)]
#[component(map_entities)]
#[reflect(Resource, MapEntities)]
struct EntityReference2(Entity);

impl MapEntities for EntityReference2 {
    fn map_entities<M: EntityMapper>(&mut self, mapper: &mut M) {
        self.0 = mapper.get_mapped(self.0);
    }
}

#[test]
fn resource_entity_reference2_is_remapped() {
    let saved_target;
    {
        let mut app = app();
        app.add_observer(save_on_default_event);
        app.register_type::<SavedTarget>()
            .register_type::<EntityReference2>();

        saved_target = app.world_mut().spawn((SavedTarget, Save)).id();
        app.insert_resource(EntityReference2(saved_target));
        let _ = app.world_mut().run_system_once(|mut commands: Commands| {
            commands.trigger_save(
                SaveWorld::default_into_file(ENTITY_SAVE_PATH2)
                    .include_resource::<EntityReference2>(),
            );
        });
    }

    {
        let mut app = app();
        app.add_observer(load_on_default_event);
        app.register_type::<SavedTarget>()
            .register_type::<EntityReference2>();

        for _ in 0..=saved_target.index_u32() {
            app.world_mut().spawn_empty();
        }

        let _ = app.world_mut().run_system_once(|mut commands: Commands| {
            commands.trigger_load(LoadWorld::default_from_file(ENTITY_SAVE_PATH2));
        });

        let world = app.world_mut();
        let mut query = world.query_filtered::<Entity, With<SavedTarget>>();
        let loaded_target = query.iter(world).next().unwrap();
        let resource_target = world.resource::<EntityReference2>().0;

        assert_ne!(saved_target, loaded_target);
        assert_eq!(resource_target, loaded_target);
        fs::remove_file(ENTITY_SAVE_PATH2).unwrap();
    }
}
