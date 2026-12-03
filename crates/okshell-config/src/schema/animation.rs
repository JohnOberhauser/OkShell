use reactive_stores::{KeyMap, Patch, PatchField, Store, StorePath};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct MenuAnimation {
    pub style: MenuAnimationStyle,
    pub open_easing: Easing,
    pub open_duration_ms: u32,
    pub close_easing: Easing,
    pub close_duration_ms: u32,
    /// Used when the menu changes size (switching menus in the same position).
    pub resize_easing: Easing,
    pub resize_duration_ms: u32,
    pub crossfade_duration_ms: u32,
    /// How strong Back, Elastic, Bounce and Spring are, in percent. 0 behaves like a plain
    /// ease-out, 100 is the full curve, above 100 exaggerates it. No effect on other easings.
    pub overshoot_strength: u32,
    /// Also animate size changes caused by a menu's own content changing
    /// (lists expanding, launcher results filtering, ...), not just menu switches.
    pub animate_content_resize: bool,
}

impl Default for MenuAnimation {
    fn default() -> Self {
        Self {
            style: MenuAnimationStyle::Slide,
            open_easing: Easing::EaseOutCubic,
            open_duration_ms: 250,
            close_easing: Easing::EaseOutCubic,
            close_duration_ms: 200,
            resize_easing: Easing::EaseOutCubic,
            resize_duration_ms: 250,
            crossfade_duration_ms: 200,
            overshoot_strength: 50,
            animate_content_resize: false,
        }
    }
}

impl MenuAnimation {
    /// `overshoot_strength` as a multiplier (50% -> 0.5).
    pub fn overshoot_factor(&self) -> f64 {
        self.overshoot_strength as f64 / 100.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize, Store, JsonSchema)]
pub enum MenuAnimationStyle {
    /// Content slides out from under the bar, like GtkRevealer.
    #[default]
    Slide,
    /// Slide + opacity.
    SlideFade,
    /// Content stays put; the visible area grows over it.
    Wipe,
    /// Wipe + opacity.
    Fade,
    /// Content scales up out of the bar edge + opacity.
    Zoom,
}

impl PatchField for MenuAnimationStyle {
    fn patch_field(
        &mut self,
        new: Self,
        path: &StorePath,
        notify: &mut dyn FnMut(&StorePath),
        _keys: Option<&KeyMap>,
    ) {
        if *self != new {
            *self = new;
            notify(path);
        }
    }
}

impl MenuAnimationStyle {
    pub fn slides(self) -> bool {
        matches!(
            self,
            MenuAnimationStyle::Slide | MenuAnimationStyle::SlideFade
        )
    }

    pub fn fades(self) -> bool {
        matches!(
            self,
            MenuAnimationStyle::SlideFade | MenuAnimationStyle::Fade | MenuAnimationStyle::Zoom
        )
    }

    pub fn to_index(&self) -> u32 {
        Self::all().iter().position(|s| s == self).unwrap_or(0) as u32
    }

    pub fn from_index(idx: u32) -> Self {
        Self::all().get(idx as usize).copied().unwrap_or_default()
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            MenuAnimationStyle::Slide => "Slide",
            MenuAnimationStyle::SlideFade => "Slide + Fade",
            MenuAnimationStyle::Wipe => "Wipe",
            MenuAnimationStyle::Fade => "Fade",
            MenuAnimationStyle::Zoom => "Zoom",
        }
    }

    pub fn display_names() -> Vec<&'static str> {
        Self::all().iter().map(|s| s.display_name()).collect()
    }

    pub fn all() -> &'static [MenuAnimationStyle] {
        &[
            MenuAnimationStyle::Slide,
            MenuAnimationStyle::SlideFade,
            MenuAnimationStyle::Wipe,
            MenuAnimationStyle::Fade,
            MenuAnimationStyle::Zoom,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize, Store, JsonSchema)]
pub enum Easing {
    Linear,
    EaseOutQuad,
    #[default]
    EaseOutCubic,
    EaseInOutCubic,
    EaseOutQuint,
    EaseOutExpo,
    /// Overshoots ~10% then settles.
    EaseOutBack,
    /// Wobbly overshoot.
    EaseOutElastic,
    /// Bounces against the final size like a dropped ball (never overshoots).
    EaseOutBounce,
    /// Damped spring, a softer overshoot + settle.
    Spring,
}

impl PatchField for Easing {
    fn patch_field(
        &mut self,
        new: Self,
        path: &StorePath,
        notify: &mut dyn FnMut(&StorePath),
        _keys: Option<&KeyMap>,
    ) {
        if *self != new {
            *self = new;
            notify(path);
        }
    }
}

impl Easing {
    /// Maps linear progress `t` in [0, 1] to eased progress. May leave [0, 1] for overshooting curves.
    pub fn apply(self, t: f64) -> f64 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Easing::Linear => t,
            Easing::EaseOutQuad => 1.0 - (1.0 - t).powi(2),
            Easing::EaseOutCubic => 1.0 - (1.0 - t).powi(3),
            Easing::EaseInOutCubic => {
                if t < 0.5 {
                    4.0 * t.powi(3)
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            Easing::EaseOutQuint => 1.0 - (1.0 - t).powi(5),
            Easing::EaseOutExpo => {
                if t >= 1.0 {
                    1.0
                } else {
                    1.0 - 2f64.powf(-10.0 * t)
                }
            }
            Easing::EaseOutBack => {
                const C1: f64 = 1.70158;
                const C3: f64 = C1 + 1.0;
                1.0 + C3 * (t - 1.0).powi(3) + C1 * (t - 1.0).powi(2)
            }
            Easing::EaseOutElastic => {
                const C4: f64 = std::f64::consts::TAU / 3.0;
                if t <= 0.0 {
                    0.0
                } else if t >= 1.0 {
                    1.0
                } else {
                    2f64.powf(-10.0 * t) * ((t * 10.0 - 0.75) * C4).sin() + 1.0
                }
            }
            Easing::EaseOutBounce => bounce_out(t),
            Easing::Spring => {
                if t >= 1.0 {
                    1.0
                } else {
                    1.0 - (-6.0 * t).exp() * (t * std::f64::consts::TAU * 1.5).cos()
                }
            }
        }
    }

    /// True for curves that overshoot or bounce, i.e. the ones `overshoot_strength` scales.
    pub fn is_bouncy(self) -> bool {
        matches!(
            self,
            Easing::EaseOutBack | Easing::EaseOutElastic | Easing::EaseOutBounce | Easing::Spring
        )
    }

    /// Like `apply`, but scales the overshoot/bounce of bouncy curves roughly linearly.
    /// `strength` 0.0 = no overshoot, 1.0 = full curve, >1.0 = exaggerated.
    pub fn apply_with_strength(self, t: f64, strength: f64) -> f64 {
        let strength = strength.max(0.0);
        let t = t.clamp(0.0, 1.0);
        let first_arrival = match self {
            Easing::EaseOutBack => {
                // Overshoot is driven by c1; c1 = 0 is exactly ease-out cubic.
                let c1 = 1.70158 * strength;
                let c3 = c1 + 1.0;
                return 1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2);
            }
            // Times at which each curve first reaches 1.0. Before that it's the initial rise,
            // after it everything is overshoot/bounce around 1.0, which gets scaled.
            Easing::EaseOutElastic => 0.075,
            Easing::Spring => 1.0 / 6.0,
            Easing::EaseOutBounce => 1.0 / 2.75,
            _ => return self.apply(t),
        };
        let v = self.apply(t);
        if t <= first_arrival {
            v
        } else {
            1.0 + (v - 1.0) * strength
        }
    }

    pub fn to_index(&self) -> u32 {
        Self::all().iter().position(|e| e == self).unwrap_or(0) as u32
    }

    pub fn from_index(idx: u32) -> Self {
        Self::all().get(idx as usize).copied().unwrap_or_default()
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Easing::Linear => "Linear",
            Easing::EaseOutQuad => "Ease Out (Quad)",
            Easing::EaseOutCubic => "Ease Out (Cubic)",
            Easing::EaseInOutCubic => "Ease In Out (Cubic)",
            Easing::EaseOutQuint => "Ease Out (Quint)",
            Easing::EaseOutExpo => "Ease Out (Expo)",
            Easing::EaseOutBack => "Back (Overshoot)",
            Easing::EaseOutElastic => "Elastic",
            Easing::EaseOutBounce => "Bounce",
            Easing::Spring => "Spring",
        }
    }

    pub fn display_names() -> Vec<&'static str> {
        Self::all().iter().map(|e| e.display_name()).collect()
    }

    pub fn all() -> &'static [Easing] {
        &[
            Easing::Linear,
            Easing::EaseOutQuad,
            Easing::EaseOutCubic,
            Easing::EaseInOutCubic,
            Easing::EaseOutQuint,
            Easing::EaseOutExpo,
            Easing::EaseOutBack,
            Easing::EaseOutElastic,
            Easing::EaseOutBounce,
            Easing::Spring,
        ]
    }
}

fn bounce_out(t: f64) -> f64 {
    const N1: f64 = 7.5625;
    const D1: f64 = 2.75;
    if t < 1.0 / D1 {
        N1 * t * t
    } else if t < 2.0 / D1 {
        let t = t - 1.5 / D1;
        N1 * t * t + 0.75
    } else if t < 2.5 / D1 {
        let t = t - 2.25 / D1;
        N1 * t * t + 0.9375
    } else {
        let t = t - 2.625 / D1;
        N1 * t * t + 0.984375
    }
}
