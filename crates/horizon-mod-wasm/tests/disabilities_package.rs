//! Exercise the distributed Disabilities package across the game's WASM boundary.
#[path = "support/bulk_files.rs"]
mod bulk_files;
#[path = "support/no_hooks.rs"]
mod no_hooks;
#[path = "../src/test_stack.rs"]
mod test_stack;

use horizon_mod_package::manifest::Package;
use horizon_mod_wasm::{WasmPackage, load};
use mod_api::*;

#[derive(Default)]
struct TestWorld {
    files: bulk_files::World,
    players: testing::FakePlayers,
    commands: testing::FakeCommands,
}

impl Host for TestWorld {}
mod_api::impl_host_areas!(TestWorld);
impl ServerHost for TestWorld {}
mod_api::impl_server_host_areas!(TestWorld, except(config, services));
impl mod_api::prelude::ConfigServerHost for TestWorld {
    fn world_data_files(&self) -> &dyn ConfigFiles {
        &self.files.world
    }
}
impl mod_api::prelude::ServicesServerHost for TestWorld {
    fn players(&self) -> &dyn Players {
        &self.players
    }
    fn commands(&mut self) -> &mut dyn Commands {
        &mut self.commands
    }
}

#[test]
#[ignore = "the Disabilities workflow supplies the packaged mod and its matching Rust std"]
fn packaged_disabilities_commands_change_the_saved_world_clock() {
    test_stack::on_guest_stack(|| {
        let path = std::path::PathBuf::from(std::env::var_os("DISABILITIES_HMOD").unwrap());
        let manifest = Package::read(&path).unwrap().manifest;
        let info = PackageInfo::new(
            manifest.id.clone(),
            manifest.version.clone(),
            PackageKind::Code,
            Side::Both,
            vec![manifest.id.clone()],
            vec![],
        );
        let std = std::fs::read(std::env::var_os("HORIZON_WASM_STD").unwrap()).unwrap();
        let package = WasmPackage {
            manifest,
            module: Package::read_wasm(&path).unwrap(),
        };
        let loaded = load(&std, vec![package]);
        assert!(loaded.refused.is_empty(), "{:?}", loaded.refused);
        loaded.initialize(&[info]).unwrap();
        mod_api::testing::with_mods(loaded.mods.into(), || {
            mod_api::__private::mark_game_thread();
            let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            let mut world = TestWorld::default();
            let mut commands = Vec::new();
            dispatch_register_commands(&mut world, &mut commands);
            for root in ["disability", "dis"] {
                assert!(
                    commands
                        .iter()
                        .any(|c| c.usage == format!("{root} timer off") && c.level == 2)
                );
            }
            let source = CommandSource::Console {
                permission: PermissionLevel::Gamemasters,
            };
            let path = ConfigPath::new("run.json").unwrap();
            for (words, args, enabled, generation) in [
                (
                    vec!["dis", "timer"],
                    vec![CommandArgument::new(
                        "minutes".into(),
                        CommandArgumentValue::Number(0.05),
                    )],
                    true,
                    0,
                ),
                (vec!["disability", "timer", "off"], vec![], false, 0),
                (vec!["dis", "reset"], vec![], false, 1),
            ] {
                let cmd = CommandInvocation::new(
                    words.into_iter().map(String::from).collect(),
                    args,
                    DimensionKey::OVERWORLD,
                    [0.0; 3],
                );
                let mut ran = false;
                dispatch_run_mod_command(&mut world, &source, &cmd, &mut ran);
                assert!(ran);
                let saved: serde_json::Value =
                    serde_json::from_slice(&world.files.world.read(&path).unwrap()).unwrap();
                assert_eq!(saved["enabled"], enabled);
                assert_eq!(saved["interval"], 60);
                assert_eq!(saved["remaining"], 60);
                assert_eq!(saved["generation"], generation);
            }
        });
    });
}
