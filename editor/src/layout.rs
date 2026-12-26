//! Where the panels are. They sit in the engine's dock, so the designer can
//! resize them, put them behind each other and close them.

use std::sync::Arc;

use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, EventEmitter, FocusHandle, Focusable,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _, Subscription,
    WeakEntity, Window, div, px,
};
use rust_i18n::t;
use ui::dock::{DockArea, DockChannel, DockItem, Panel, PanelEvent, PanelView};
use ui::workspace::Workspace;

use crate::panel::PlanetEditor;

/// Keeps these panels apart from those of other editors. The others use 0 to 24.
const CHANNEL: DockChannel = DockChannel(25);
const BIOMES_WIDTH: f32 = 230.0;
const MAP_HEIGHT: f32 = 230.0;

/// The parts of the tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Biomes,
    Globe,
    Map,
}

/// One panel. The tab does the work: a panel only shows its part of it.
struct PartPanel {
    editor: WeakEntity<PlanetEditor>,
    part: Part,
    focus: FocusHandle,
    _follows: Option<Subscription>,
}

impl EventEmitter<PanelEvent> for PartPanel {}

impl Focusable for PartPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Panel for PartPanel {
    fn panel_name(&self) -> &'static str {
        match self.part {
            Part::Biomes => "planet-biomes",
            Part::Globe => "planet-globe",
            Part::Map => "planet-map",
        }
    }

    fn title(&self, _: &Window, _: &App) -> AnyElement {
        let title = match self.part {
            Part::Biomes => t!("Terrain.Panel.Biomes"),
            Part::Globe => t!("Terrain.Panel.Globe"),
            Part::Map => t!("Terrain.Panel.Map"),
        };
        div().text_sm().child(title.to_string()).into_any_element()
    }

    fn inner_padding(&self, _: &App) -> bool {
        false
    }
}

impl Render for PartPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let part = self.part;
        let shown = self.editor.upgrade().map(|editor| {
            editor.update(cx, |editor, cx| match part {
                Part::Biomes => editor.biomes(cx),
                Part::Globe => editor.globe_part(cx),
                Part::Map => editor.map_part(cx),
            })
        });
        div().size_full().track_focus(&self.focus).children(shown)
    }
}

/// The biomes on the left, the globe, and the flat map below it.
fn arrange(
    editor: &WeakEntity<PlanetEditor>,
    area: &Entity<DockArea>,
    window: &mut Window,
    cx: &mut App,
) {
    let dock = area.downgrade();
    let tabs = |part: Part, window: &mut Window, cx: &mut App| {
        let panel = cx.new(|cx| PartPanel {
            editor: editor.clone(),
            part,
            focus: cx.focus_handle(),
            _follows: editor
                .upgrade()
                .map(|editor| cx.observe(&editor, |_, _, cx| cx.notify())),
        });
        let panel: Arc<dyn PanelView> = Arc::new(panel);
        DockItem::tabs(vec![panel], Some(0), &dock, window, cx)
    };
    let biomes = tabs(Part::Biomes, window, cx);
    let globe = tabs(Part::Globe, window, cx);
    let map = tabs(Part::Map, window, cx);
    area.update(cx, |area, cx| {
        area.set_center(globe, window, cx);
        area.set_left_dock(biomes, Some(px(BIOMES_WIDTH)), true, window, cx);
        area.set_bottom_dock(map, Some(px(MAP_HEIGHT)), true, window, cx);
    });
}

impl PlanetEditor {
    /// The dock with every panel, built when it is first shown.
    pub fn dock(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<Workspace> {
        if let Some(workspace) = &self.workspace {
            return workspace.clone();
        }
        let workspace =
            cx.new(|cx| Workspace::new_with_channel("planet-workspace", CHANNEL, window, cx));
        let area = workspace.read(cx).dock_area().clone();
        arrange(&cx.entity().downgrade(), &area, window, cx);
        self.workspace = Some(workspace.clone());
        workspace
    }

    /// Puts the panels back where they were at first.
    pub fn reset_layout(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(workspace) = &self.workspace {
            let area = workspace.read(cx).dock_area().clone();
            arrange(&cx.entity().downgrade(), &area, window, cx);
            // The panel that had the keys is gone.
            window.focus(&self.focus_handle(cx), cx);
        }
    }
}
