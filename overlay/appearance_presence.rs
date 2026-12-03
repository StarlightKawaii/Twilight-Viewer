//! Keep loading distinct from an intentionally visible avatar preview.
pub(crate) fn drawable(model:&aurora_render::preview::Model)->bool {
    model.parts.iter().any(|part|part.indices.len()>=3 && !part.vertices.is_empty())
}
pub(crate) fn first_person_body_default(visible:&mut bool,migrated:&mut bool)->bool {
    if *migrated{return false;}
    *visible=true;*migrated=true;true
}
