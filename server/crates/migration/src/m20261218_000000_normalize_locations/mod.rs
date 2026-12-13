super::forward_only_migration!(
    m20261218_000000_normalize_locations,
    "Rollback cannot distinguish empty location strings from existing NULLs"
);
