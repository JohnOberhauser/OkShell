use crate::schema::common::clamped_f64;

clamped_f64! {
    pub struct ThemeFilterStrength(0.0, 1.0);
}

clamped_f64! {
    pub struct ContrastFilterStrength(0.0, 2.0);
}
