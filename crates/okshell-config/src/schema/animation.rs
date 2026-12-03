use reactive_stores::{KeyMap, Patch, PatchField, Store, StorePath};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct MenuAnimation {
    pub style: MenuAnimationStyle,
    pub open_ease: Ease,
    pub open_ease_type: EaseType,
    pub open_duration_ms: u32,
    pub close_ease: Ease,
    pub close_ease_type: EaseType,
    pub close_duration_ms: u32,
    /// Used when the menu changes size (switching menus in the same position).
    pub resize_ease: Ease,
    pub resize_ease_type: EaseType,
    pub resize_duration_ms: u32,
    pub crossfade_duration_ms: u32,
    /// How strong Back, Elastic, Bounce and Spring are, in percent. 0 removes the overshoot,
    /// 100 is the full curve, above 100 exaggerates it. No effect on other ease types.
    pub overshoot_strength: u32,
    /// Also animate size changes caused by a menu's own content changing
    /// (lists expanding, launcher results filtering, ...), not just menu switches.
    pub animate_content_resize: bool,
}

impl Default for MenuAnimation {
    fn default() -> Self {
        Self {
            style: MenuAnimationStyle::Slide,
            open_ease: Ease::Out,
            open_ease_type: EaseType::Cubic,
            open_duration_ms: 250,
            close_ease: Ease::Out,
            close_ease_type: EaseType::Cubic,
            close_duration_ms: 200,
            resize_ease: Ease::Out,
            resize_ease_type: EaseType::Cubic,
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

/// Which end of the animation the curve's acceleration happens at.
// No `Store` derive: it generates a snake_case accessor per variant and `In` -> `in` is a keyword.
// Not needed anyway; this is only read as a whole value, and `Patch` just needs `PatchField`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize, JsonSchema)]
pub enum Ease {
    /// Starts slow, ends fast.
    In,
    /// Starts fast, ends slow.
    #[default]
    Out,
    /// Slow at both ends.
    InOut,
}

impl PatchField for Ease {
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

impl Ease {
    pub fn to_index(&self) -> u32 {
        Self::all().iter().position(|e| e == self).unwrap_or(0) as u32
    }

    pub fn from_index(idx: u32) -> Self {
        Self::all().get(idx as usize).copied().unwrap_or_default()
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Ease::In => "Ease In",
            Ease::Out => "Ease Out",
            Ease::InOut => "Ease In & Out",
        }
    }

    pub fn display_names() -> Vec<&'static str> {
        Self::all().iter().map(|e| e.display_name()).collect()
    }

    pub fn all() -> &'static [Ease] {
        &[Ease::In, Ease::Out, Ease::InOut]
    }
}

/// The shape of the curve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize, Store, JsonSchema)]
pub enum EaseType {
    /// Constant speed; ignores `Ease`.
    Linear,
    Quad,
    #[default]
    Cubic,
    Quint,
    Expo,
    /// Overshoots then settles.
    Back,
    /// Wobbly overshoot.
    Elastic,
    /// Bounces against the end value like a dropped ball.
    Bounce,
    /// Damped spring, a softer overshoot + settle.
    Spring,
}

impl PatchField for EaseType {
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

impl EaseType {
    /// Maps linear progress `t` in [0, 1] to eased progress.
    ///
    /// `strength` scales the overshoot of Back, Elastic, Bounce and Spring
    /// (0.0 = none, 1.0 = full curve, >1.0 = exaggerated) and is ignored by the others.
    /// Overshooting types can leave [0, 1].
    pub fn apply(self, ease: Ease, t: f64, strength: f64) -> f64 {
        let t = t.clamp(0.0, 1.0);
        match ease {
            Ease::Out => self.out(t, strength),
            Ease::In => 1.0 - self.out(1.0 - t, strength),
            Ease::InOut => {
                if t < 0.5 {
                    (1.0 - self.out(1.0 - 2.0 * t, strength)) / 2.0
                } else {
                    (1.0 + self.out(2.0 * t - 1.0, strength)) / 2.0
                }
            }
        }
    }

    /// True for types that overshoot or bounce, i.e. the ones `strength` scales.
    pub fn is_bouncy(self) -> bool {
        matches!(
            self,
            EaseType::Back | EaseType::Elastic | EaseType::Bounce | EaseType::Spring
        )
    }

    /// The ease-out form of each curve. The other directions are mirrors of it.
    fn out(self, t: f64, strength: f64) -> f64 {
        let strength = strength.max(0.0);
        match self {
            EaseType::Linear => t,
            EaseType::Quad => 1.0 - (1.0 - t).powi(2),
            EaseType::Cubic => 1.0 - (1.0 - t).powi(3),
            EaseType::Quint => 1.0 - (1.0 - t).powi(5),
            EaseType::Expo => {
                if t >= 1.0 {
                    1.0
                } else {
                    1.0 - 2f64.powf(-10.0 * t)
                }
            }
            EaseType::Back => {
                // Overshoot is driven by c1; c1 = 0 is exactly cubic.
                let c1 = 1.70158 * strength;
                let c3 = c1 + 1.0;
                1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
            }
            // Before each curve first reaches 1.0 it's the initial rise; after that everything is
            // overshoot/bounce around 1.0, which gets scaled by strength.
            EaseType::Elastic => scale_after(t, 0.075, elastic_out(t), strength),
            EaseType::Spring => scale_after(t, 1.0 / 6.0, spring_out(t), strength),
            EaseType::Bounce => scale_after(t, 1.0 / 2.75, bounce_out(t), strength),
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
            EaseType::Linear => "Linear",
            EaseType::Quad => "Quad",
            EaseType::Cubic => "Cubic",
            EaseType::Quint => "Quint",
            EaseType::Expo => "Expo",
            EaseType::Back => "Back",
            EaseType::Elastic => "Elastic",
            EaseType::Bounce => "Bounce",
            EaseType::Spring => "Spring",
        }
    }

    pub fn display_names() -> Vec<&'static str> {
        Self::all().iter().map(|e| e.display_name()).collect()
    }

    pub fn all() -> &'static [EaseType] {
        &[
            EaseType::Linear,
            EaseType::Quad,
            EaseType::Cubic,
            EaseType::Quint,
            EaseType::Expo,
            EaseType::Back,
            EaseType::Elastic,
            EaseType::Bounce,
            EaseType::Spring,
        ]
    }
}

fn scale_after(t: f64, first_arrival: f64, v: f64, strength: f64) -> f64 {
    if t <= first_arrival {
        v
    } else {
        1.0 + (v - 1.0) * strength
    }
}

fn elastic_out(t: f64) -> f64 {
    const C4: f64 = std::f64::consts::TAU / 3.0;
    if t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        2f64.powf(-10.0 * t) * ((t * 10.0 - 0.75) * C4).sin() + 1.0
    }
}

fn spring_out(t: f64) -> f64 {
    if t >= 1.0 {
        1.0
    } else {
        1.0 - (-6.0 * t).exp() * (t * std::f64::consts::TAU * 1.5).cos()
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
