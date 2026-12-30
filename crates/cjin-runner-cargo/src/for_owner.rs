use crate::listing_build::ListingBuild;

impl ListingBuild {
    pub(super) fn for_owner(owner: Option<&str>) -> Self {
        Self { roots: owner.into_iter().map(str::to_owned).collect(), ..Self::default() }
    }
}
