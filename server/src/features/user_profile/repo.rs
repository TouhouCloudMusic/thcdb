use auth_core::permission::Permission;
use entity::enums::{CorrectionStatus, CorrectionType};
use entity::relation::UserRelationExt;
use entity::{user, user_following};
use infra_db::{DatabaseTransaction, SeaOrmRepository};
use macros::FieldName;
use sea_orm::prelude::Expr;
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, FromQueryResult,
    JoinType, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, QueryTrait,
    RelationTrait,
};
use sea_query::{Alias, Func, Query, SimpleExpr, UnionType};

use crate::features::auth::UserRole;
use crate::features::user::User;
use crate::features::user_profile::{UserProfile, UserProfileStats};
use crate::infra::database::error::{DatabaseError, DatabaseResultExt};

#[cfg(all(test, feature = "integration-test"))]
mod tests;

#[infra_db::observe("user_profile.find_user_id_by_name")]
pub(crate) async fn find_user_id_by_name(
    repo: &SeaOrmRepository,
    name: &str,
) -> Result<Option<i32>, DatabaseError> {
    let user_id = user::Entity::find()
        .select_only()
        .column(user::Column::Id)
        .filter(user::Column::Name.eq(name))
        .into_tuple::<i32>()
        .one(&repo.conn)
        .await
        .db_context("find user ID by name")?;

    Ok(user_id)
}

#[infra_db::observe("user_profile.is_user_email_verified")]
pub(crate) async fn is_user_email_verified(
    tx: &DatabaseTransaction,
    user_id: i32,
) -> Result<bool, DatabaseError> {
    let email_verified = user::Entity::find_by_id(user_id)
        .select_only()
        .column(user::Column::EmailVerified)
        .into_tuple::<bool>()
        .one(tx)
        .await
        .db_context("check follow target email verification")?;

    Ok(email_verified.unwrap_or(false))
}

#[infra_db::observe("user_profile.find_by_name")]
pub(crate) async fn find_by_name(
    repo: &SeaOrmRepository,
    name: &str,
) -> Result<Option<UserProfile>, DatabaseError> {
    use entity::*;

    const AVATAR_ALIAS: &str = "a";
    const BANNER_ALIAS: &str = "b";

    #[derive(FromQueryResult, FieldName)]
    #[sea_orm(entity = "user::Entity", from_query_result)]
    struct UserProfileRaw {
        pub id: i32,
        pub name: String,
        pub last_login: chrono::DateTime<chrono::FixedOffset>,
        pub bio: Option<String>,
        pub avatar_url: Option<String>,
        pub banner_url: Option<String>,
    }

    impl sea_orm::IntoIdentity for UserProfileRawFieldName {
        fn into_identity(self) -> sea_orm::Identity {
            self.as_str().into_identity()
        }
    }

    let avatar_alias = Alias::new(AVATAR_ALIAS);
    let banner_alias = Alias::new(BANNER_ALIAS);

    let Some(profile) = user::Entity::find()
        .filter(user::Column::Name.eq(name))
        .join_as(
            JoinType::LeftJoin,
            UserRelationExt::Avatar.def(),
            avatar_alias.clone(),
        )
        .join_as(
            JoinType::LeftJoin,
            UserRelationExt::ProfileBanner.def(),
            banner_alias.clone(),
        )
        .select_only()
        .column(user::Column::Id)
        .column(user::Column::Name)
        .column(user::Column::LastLogin)
        .column(user::Column::Bio)
        .column_as(
            Expr::col((avatar_alias.clone(), image::Column::ObjectKey)),
            UserProfileRawFieldName::AvatarUrl,
        )
        .column_as(
            Expr::col((banner_alias.clone(), image::Column::ObjectKey)),
            UserProfileRawFieldName::BannerUrl,
        )
        .into_model::<UserProfileRaw>()
        .one(&repo.conn)
        .await
        .db_context("find user profile")?
    else {
        return Ok(None);
    };

    let user_roles = user_role::Entity::find()
        .column(user_role::Column::RoleId)
        .filter(user_role::Column::UserId.eq(profile.id))
        .all(&repo.conn)
        .await
        .db_context("find user profile roles")?;
    let permissions = find_user_permission_names(profile.id, &repo.conn)
        .await
        .db_context("find user profile permissions")?;
    let stats = find_profile_stats(profile.id, &repo.conn)
        .await
        .db_context("find user profile stats")?;

    Ok(Some(UserProfile {
        id: profile.id,
        name: profile.name,
        last_login: profile.last_login,
        avatar_url: profile.avatar_url,
        banner_url: profile.banner_url,
        roles: user_roles
            .into_iter()
            .map(UserRole::try_from)
            .collect::<Result<_, _>>()?,
        permissions,
        is_following: None,
        bio: profile.bio,
        stats,
        settings: None,
    }))
}

#[infra_db::observe("user_profile.load_following_state")]
pub(crate) async fn with_following(
    repo: &SeaOrmRepository,
    profile: &mut UserProfile,
    current_user: &User,
) -> Result<(), DatabaseError> {
    if profile.name == current_user.name {
        return Ok(());
    }

    let sub_query = entity::user::Entity::find()
        .select_only()
        .column(entity::user::Column::Id)
        .filter(entity::user::Column::Name.eq(&profile.name))
        .into_query();

    let res = user_following::Entity::find()
        .select_only()
        .column(user_following::Column::FollowingId)
        .filter(user_following::Column::UserId.eq(current_user.id))
        .filter(user_following::Column::FollowingId.in_subquery(sub_query))
        .count(&repo.conn)
        .await
        .db_context("check user profile follow relationship")?;

    profile.is_following = Some(res > 0);

    Ok(())
}

async fn find_user_permission_names(
    user_id: i32,
    conn: &impl ConnectionTrait,
) -> Result<Vec<Permission>, DbErr> {
    infra_db::trace("user_profile.find_user_permission_names", async {
        use entity::{permission, role_permission, user_role};

        let names = user_role::Entity::find()
            .select_only()
            .column(permission::Column::Name)
            .filter(user_role::Column::UserId.eq(user_id))
            .join(JoinType::InnerJoin, user_role::Relation::Role.def())
            .join(
                JoinType::InnerJoin,
                role_permission::Relation::Role.def().rev(),
            )
            .join(
                JoinType::InnerJoin,
                role_permission::Relation::Permission.def(),
            )
            .order_by_asc(permission::Column::Name)
            .distinct()
            .into_tuple::<String>()
            .all(conn)
            .await?;

        names
            .into_iter()
            .map(|name| Permission::try_from(name).map_err(DbErr::Custom))
            .collect()
    })
    .await
}

#[fastrace::trace(name = "user_profile.find_profile_stats")]
async fn find_profile_stats(
    user_id: i32,
    conn: &impl ConnectionTrait,
) -> Result<UserProfileStats, DbErr> {
    use entity::{
        artist_tag_vote, correction, release_tag_vote, song_tag_vote,
    };

    #[derive(FromQueryResult)]
    struct UserProfileStatsRow {
        edit_count: i64,
        vote_count: i64,
    }

    let edit_count_query = Query::select()
        .expr(Expr::val(1).count())
        .from(correction::Entity)
        .and_where(correction::Column::AuthorId.eq(user_id))
        .and_where(correction::Column::Status.eq(CorrectionStatus::Approved))
        .and_where(
            correction::Column::Type
                .is_in([CorrectionType::Create, CorrectionType::Update]),
        )
        .to_owned();

    let vote_count_alias = Alias::new("vote_count");
    let votes_alias = Alias::new("votes");

    let artist_vote_count_query = Query::select()
        .expr_as(Expr::val(1).count(), vote_count_alias.clone())
        .from(artist_tag_vote::Entity)
        .and_where(artist_tag_vote::Column::UserId.eq(user_id))
        .to_owned();

    let release_vote_count_query = Query::select()
        .expr_as(Expr::val(1).count(), vote_count_alias.clone())
        .from(release_tag_vote::Entity)
        .and_where(release_tag_vote::Column::UserId.eq(user_id))
        .to_owned();

    let song_vote_count_query = Query::select()
        .expr_as(Expr::val(1).count(), vote_count_alias.clone())
        .from(song_tag_vote::Entity)
        .and_where(song_tag_vote::Column::UserId.eq(user_id))
        .to_owned();

    let mut vote_union_query = artist_vote_count_query;
    vote_union_query.union(UnionType::All, release_vote_count_query);
    vote_union_query.union(UnionType::All, song_vote_count_query);

    let vote_count_query = Query::select()
        .expr(Func::coalesce([
            Expr::col((votes_alias.clone(), vote_count_alias.clone()))
                .sum()
                .cast_as("bigint"),
            Expr::val(0_i64).into(),
        ]))
        .from_subquery(vote_union_query.take(), votes_alias.clone())
        .to_owned();

    let query = Query::select()
        .expr_as(
            SimpleExpr::SubQuery(
                None,
                Box::new(edit_count_query.into_sub_query_statement()),
            ),
            Alias::new("edit_count"),
        )
        .expr_as(
            SimpleExpr::SubQuery(
                None,
                Box::new(vote_count_query.into_sub_query_statement()),
            ),
            Alias::new("vote_count"),
        )
        .to_owned();

    let stmt = conn.get_database_backend().build(&query);

    let row = UserProfileStatsRow::find_by_statement(stmt)
        .one(conn)
        .await?
        .expect("profile stats aggregate query returns exactly one row");

    Ok(UserProfileStats {
        edit_count: row
            .edit_count
            .try_into()
            .expect("COUNT result is non-negative"),
        vote_count: row
            .vote_count
            .try_into()
            .expect("COUNT result is non-negative"),
    })
}
