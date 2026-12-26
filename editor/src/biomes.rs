//! The list of the planet's biomes, on the left.

use gpui::{
    AnyElement, ClickEvent, Context, Div, ElementId, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Rgba, SharedString, StatefulInteractiveElement as _, Styled as _, div, px,
};
use rust_i18n::t;
use terrain_design::shares::Share;
use terrain_world::{Biome, Color};
use ui::button::{Button, ButtonVariants as _};
use ui::{ActiveTheme as _, IconName, Sizable as _, h_flex, v_flex};

use crate::panel::PlanetEditor;

pub fn color(Color([r, g, b]): Color) -> Hsla {
    let [r, g, b] = [r, g, b].map(|part| f32::from(part) / 255.0);
    Rgba { r, g, b, a: 1.0 }.into()
}

/// A share as text. A biome that exists never reads as nothing.
fn percent(share: f64) -> String {
    let percent = share * 100.0;
    if percent <= 0.0 {
        "0%".to_owned()
    } else if percent < 1.0 {
        "<1%".to_owned()
    } else {
        format!("{percent:.0}%")
    }
}

impl PlanetEditor {
    /// The biomes: those on the climate chart by name, then the special ones in
    /// their order, for the topmost wins.
    pub fn biomes(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(recipe) = self.recipe().cloned() else {
            return div().into_any_element();
        };
        let (mut special, mut chart): (Vec<&Biome>, Vec<&Biome>) = recipe
            .biomes
            .values()
            .partition(|biome| biome.special.is_some());
        chart.sort_by(|a, b| a.name.cmp(&b.name));
        special.sort_by_key(|biome| biome.special.as_ref().map(|special| special.order));
        let faint = cx.theme().muted_foreground;
        let heading = |text: String| {
            let line = div().px_2().pt_2().pb_1().text_xs().text_color(faint);
            line.child(text)
        };
        let none_selected = self.chosen.is_none();
        let whole = row("planet-all-biomes".into(), none_selected, cx)
            .child(div().flex_1().child(t!("Terrain.Biomes.Whole").to_string()))
            .on_click(cx.listener(|this, _, _, cx| this.choose(None, cx)));
        let mut list = v_flex()
            .id("planet-biomes")
            .size_full()
            .overflow_y_scroll()
            .py_1()
            .child(whole);
        for (title, biomes) in [
            (t!("Terrain.Biomes.Climate"), chart),
            (t!("Terrain.Biomes.Special"), special),
        ] {
            if !biomes.is_empty() {
                let rows = biomes.into_iter().map(|biome| self.biome(biome, cx));
                let rows: Vec<_> = rows.collect();
                list = list.child(heading(title.to_string())).children(rows);
            }
        }
        list.into_any_element()
    }

    fn biome(&self, biome: &Biome, cx: &mut Context<Self>) -> AnyElement {
        let slot = biome.slot;
        let selected = self.chosen == Some(slot);
        let share = self.shares().map(|shares| shares.share(slot));
        let (text, tip) = match share {
            Some(Share::OfLand(share)) => (percent(share), t!("Terrain.Biomes.OfLand")),
            Some(Share::OfPlanet(share)) => (percent(share), t!("Terrain.Biomes.OfPlanet")),
            None => (String::new(), t!("Terrain.Biomes.OfLand")),
        };
        let grows = share.is_none_or(|share| match share {
            Share::OfLand(share) | Share::OfPlanet(share) => share > 0.0,
        });
        let faint = cx.theme().muted_foreground;
        let tip: SharedString = tip.to_string().into();
        let share = div()
            .id(ElementId::Name(format!("planet-share-{slot}").into()))
            .text_xs()
            .text_color(faint)
            .tooltip(move |window, cx| ui::tooltip::Tooltip::new(tip.clone()).build(window, cx))
            .child(text);
        let go = selected.then(|| {
            Button::new("planet-go-there")
                .xsmall()
                .ghost()
                .icon(IconName::MapPin)
                .tooltip(t!("Terrain.Biomes.GoThere").to_string())
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.go_to(slot, cx);
                }))
        });
        let name = div()
            .flex_1()
            .min_w_0()
            .truncate()
            .child(biome.name.clone());
        row(format!("planet-biome-{slot}").into(), selected, cx)
            .child(
                div()
                    .flex_none()
                    .size_3()
                    .rounded_full()
                    .bg(color(biome.map_color)),
            )
            .child(if grows { name } else { name.text_color(faint) })
            .children(go)
            .child(share)
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                if event.click_count() >= 2 {
                    this.go_to(slot, cx);
                } else {
                    this.choose(Some(slot), cx);
                }
            }))
            .into_any_element()
    }
}

fn row(id: SharedString, selected: bool, cx: &gpui::App) -> gpui::Stateful<Div> {
    let theme = cx.theme();
    let (active, hover) = (theme.list_active, theme.list_hover);
    let row = h_flex()
        .id(ElementId::Name(id))
        .h(px(26.0))
        .mx_1()
        .px_2()
        .gap_2()
        .rounded_sm()
        .text_sm()
        .cursor_pointer();
    if selected {
        row.bg(active)
    } else {
        row.hover(move |style| style.bg(hover))
    }
}

#[cfg(test)]
mod tests {
    use super::percent;

    #[test]
    fn a_small_share_is_not_nothing() {
        assert_eq!(percent(0.0), "0%");
        assert_eq!(percent(0.0004), "<1%");
        assert_eq!(percent(0.236), "24%");
    }
}
