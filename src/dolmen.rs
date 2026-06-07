use crate::Tui;
use dolmen::prelude::*;

/// The plugin for the TUI system.
/// Add this to set up the required resources and commands.
#[derive(Clone)]
pub struct TuiPlugin;

impl Plugin for TuiPlugin {
    fn build(self, context: &mut Context) -> dolmen::Result<()> {
        context.add_resource(TuiNewTabTypes::default());
        context.add_command(
            Command::new("tui").about("Opens an empty TUI session."),
            process_tui_command,
        )?;
        context
            .get_resource_mut::<TuiNewTabTypes>()
            .unwrap()
            .register_new_tab_type::<AboutTabImpl>("About Training Assistant");
        Ok(())
    }
}

#[derive(Resource, Default)]
pub struct TuiRes(Tui);
