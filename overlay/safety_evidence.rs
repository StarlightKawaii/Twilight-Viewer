//! Safety evidence shares the inventory UUID rule, including at export time.
//! Reference: LLViewerInventoryItem::getProtectedAssetUUID and the UUID field
//! of LLFloaterTexturePicker (Legacy Viewer llviewerinventory.cpp/lltexturectrl.cpp).
use crate::asset_safety::{Flag, Kind};
use crate::world::inventory::asset_ids::AssetIds;
use uuid::Uuid;

#[derive(Clone)]
pub(crate) struct Evidence {
    pub id: u128,
    pub kind: Kind,
    pub objects: Vec<Uuid>,
    at: chrono::DateTime<chrono::Utc>,
    reason: String,
    region: String,
    position: [f32; 3],
}

impl Evidence {
    pub(crate) fn new(flag: Flag, objects: Vec<Uuid>, region: String, position: [f32; 3]) -> Self {
        Self {
            id: flag.id,
            kind: flag.kind,
            objects,
            at: flag.at.into(),
            reason: flag.reason,
            region,
            position,
        }
    }

    pub(crate) fn kind_label(&self) -> &'static str {
        match self.kind {
            Kind::Texture => aurora_i18n::tr!("twilight-safety-kind-texture"),
            Kind::Mesh => aurora_i18n::tr!("twilight-safety-kind-mesh"),
        }
    }

    /// Do not cache a displayed/exported string: permissions may have changed
    /// since the refusal. The caller supplies fresh diagnostic permissions.
    pub(crate) fn text(&self, ids: &AssetIds) -> String {
        aurora_i18n::tr!(
            "twilight-safety-evidence",
            time = self.at.to_rfc3339(),
            kind = self.kind_label(),
            asset = ids.id(Uuid::from_u128(self.id)).to_string(),
            reason = ids.hide_in(&self.reason),
            region = self.region.as_str(),
            position = format!(
                "{:.1}, {:.1}, {:.1}",
                self.position[0], self.position[1], self.position[2]
            ),
            // Scene object UUIDs identify the reported objects, not their assets.
            objects = self
                .objects
                .iter()
                .map(Uuid::to_string)
                .collect::<Vec<_>>()
                .join(", "),
        )
    }
}
