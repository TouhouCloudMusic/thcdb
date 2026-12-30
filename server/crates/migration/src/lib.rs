use sea_orm_migration::prelude::*;

pub struct Migrator;

macro_rules! migrations {
    ($($path:ident),+ $(,)?) => {
        $(mod $path;)+

        #[async_trait::async_trait]
        impl MigratorTrait for Migrator {
            fn migrations() -> Vec<Box<dyn MigrationTrait>> {
                vec![
                    $(Box::new($path::Migration)),+
                ]
            }
        }
    };
}

migrations![
    m20250403_165328_init_database,
    m20250415_011212_create_user_following,
    m20250415_021231_simplify_column_names,
    m20250415_034740_fix_release_catalog_num,
    m20250415_143551_add_user_profile_banner,
    m20250421_023142_add_user_bio,
    m20250426_014449_add_artist_location,
    m20250426_174454_remove_join_leave_type,
    m20250427_223913_create_image_queue,
    m20250427_233244_create_artist_image,
    m20250501_115956_add_storage_backend,
    m20250503_123235_rename_group_member,
    m20250509_215750_add_more_artist_location,
    m20250516_062600_image_ref_count,
    m20250605_073000_create_release_image,
    m20250606_140000_defer_user_fkey,
    m20250607_092000_remove_image_ref_count,
    m20250607_095500_seeding_language_data,
    m20250717_000000_create_song_lyrics,
    m20250727_120000_enable_pg_trgm,
    m20250808_153600_add_credit_role_entity_type,
    m20250828_124137_change_duration_to_integer,
    m20250901_053512_create_release_disc,
    m20250918_080000_make_song_credit_role_optional,
    m20250928_235900_add_event_location,
    m20251001_090000_fix_event_validate_date,
    m20251202_000000_create_tag_vote,
    m20260106_000000_fix_pg_trgm_lower_indexes,
    m20260111_000000_create_permission_tables,
    m20260111_000001_create_role_change_audit,
    m20260114_000000_fix_image_queue_created_by,
    m20260120_000000_create_notification_tables,
    m20260120_000001_seed_notification_kind,
    m20260120_000002_seed_entity_type,
    m20260121_000000_user_settings_json,
    m20260209_000000_add_user_email_verification,
    m20260223_000000_user_role_on_delete_cascade,
    m20260401_000000_create_song_relation_history,
    m20260415_000000_fix_tag_alternative_name_fkeys,
    m20260418_000000_add_user_collection_item_position,
    m20260503_000000_add_correction_comment_constraints_and_indexes,
    m20260514_000001_move_comments_to_threads,
    m20260523_000000_create_user_collection_follow,
    m20260528_000000_add_user_collection_item_entity_lookup_index,
    m20260530_000000_drop_notification_tables,
    m20260531_000000_create_notification_inbox,
    m20260603_000000_create_subscriptions,
    m20260604_000000_add_image_queue_to_comment_target,
    m20260604_000001_add_pending_correction_unique_index,
    m20260728_000000_drop_user_role_change_audit,
    m20260728_000001_drop_permission_description,
    m20260730_000000_rename_user_collection_item_position_to_sort_key,
    m20260820_000000_rename_comment_reply_relation,
    m20260822_000000_rename_notification_user_columns,
    m20260828_000000_add_missing_entity_links,
    m20260907_000000_add_collection_item_added_at,
    m20260908_000000_share_image_objects,
    m20260909_000000_create_rating,
    m20260915_000001_add_song_relation_direction,
    m20260922_000000_create_entity_popularity,
    m20261126_000000_add_image_queue_submission_note,
    m20261126_000000_cascade_artist_membership_metadata,
    m20261127_000000_move_image_queue_targets,
    m20261211_000000_remove_image_queue_reverted,
    m20261213_000000_create_correction_submissions,
    m20261215_000000_add_release_disc_lookup_index,
    m20261215_000000_normalize_links,
    m20261215_000001_order_entity_relations,
    m20261215_000002_order_bidirectional_relations,
    m20261215_000004_add_artist_credit_fields,
    m20261218_000000_normalize_locations,
    m20261219_000000_enforce_track_disc_release,
    m20261220_000000_deduplicate_localized_names_titles_and_tenures,
    m20261224_000000_allow_parallel_corrections,
    m20261229_000000_group_correction_snapshot_dates,
    m20261230_000000_unify_catalog_alternative_names,
    m20261230_000001_add_catalog_search_keys,
];

macro_rules! migration {
    ($name:ident) => {
        use sea_orm_migration::prelude::*;
        pub struct Migration;

        impl MigrationName for Migration {
            fn name(&self) -> &str {
                stringify! {$name}
            }
        }

        #[async_trait::async_trait]
        impl MigrationTrait for Migration {
            async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
                let db = manager.get_connection();

                db.execute_unprepared(include_str!("up.sql")).await?;

                Ok(())
            }

            async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
                let db = manager.get_connection();

                db.execute_unprepared(include_str!("down.sql")).await?;

                Ok(())
            }
        }
    };
}
use migration;

macro_rules! forward_only_migration {
    ($name:ident, $reason:literal) => {
        use sea_orm_migration::prelude::*;

        pub struct Migration;

        impl MigrationName for Migration {
            fn name(&self) -> &'static str {
                stringify!($name)
            }
        }

        #[async_trait::async_trait]
        impl MigrationTrait for Migration {
            async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
                manager
                    .get_connection()
                    .execute_unprepared(include_str!("up.sql"))
                    .await?;
                Ok(())
            }

            async fn down(
                &self,
                _manager: &SchemaManager,
            ) -> Result<(), DbErr> {
                Err(DbErr::Migration($reason.into()))
            }
        }
    };
}
use forward_only_migration;
