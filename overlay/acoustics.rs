//! Local material hints, deliberately independent of visual gloss/metalness.
pub(crate) fn reflectivity(material: u8) -> f32 {
    match material { 1 => 0.70, 2 => 0.55, 3 => 0.85, 4 => 0.30, _ => 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unmarked_and_unknown_materials_do_not_reflect() {
        assert_eq!(reflectivity(0), 0.0);
        assert_eq!(reflectivity(255), 0.0);
        assert!(reflectivity(3) > reflectivity(1));
        assert!(reflectivity(1) > reflectivity(4));
    }
}
