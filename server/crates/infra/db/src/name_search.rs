use sea_orm::{ColumnTrait, EntityName, EntityTrait, QueryTrait, Select};
use sea_query::extension::postgres::PgBinOper;
use sea_query::{
    Alias, BinOper, Expr, ExprTrait, Func, JoinType, NullOrdering, Order,
    Query, SelectStatement, SimpleExpr, UnionType,
};

use crate::error::{DatabaseError, DatabaseResultExt};
use crate::search_key;

#[derive(Clone, Copy)]
pub enum NameSearchMode {
    PrefixForShortTerms,
    Trigram,
}

impl NameSearchMode {
    fn uses_prefix(self, term: &str) -> bool {
        match self {
            Self::PrefixForShortTerms => term.chars().count() < 3,
            Self::Trigram => false,
        }
    }
}

fn literal_prefix(prefix: &str) -> String {
    let mut pattern = String::with_capacity(prefix.len() + 1);
    for character in prefix.chars() {
        if matches!(character, '\\' | '%' | '_') {
            pattern.push('\\');
        }
        pattern.push(character);
    }
    pattern.push('%');
    pattern
}

struct MatchTerm {
    lowercase: SimpleExpr,
    prefix: Option<SimpleExpr>,
}

impl MatchTerm {
    fn candidates<C: ColumnTrait>(
        &self,
        id: C,
        column: C,
        matched_name: SimpleExpr,
        normalized: bool,
    ) -> SelectStatement {
        let value = Func::lower(column.into_expr());
        // Some locales produce no trigrams for a name even when the text matches exactly.
        let exact =
            value.clone().binary(BinOper::Equal, self.lowercase.clone());
        let predicate = self.prefix.as_ref().map_or_else(
            || {
                exact.clone().or(value
                    .clone()
                    .binary(PgBinOper::Similarity, self.lowercase.clone()))
            },
            |pattern| value.clone().binary(BinOper::Like, pattern.clone()),
        );
        let distance = Expr::case(exact, 0.0_f32).finally(
            value.binary(PgBinOper::SimilarityDistance, self.lowercase.clone()),
        );

        Query::select()
            .expr_as(id.into_expr(), Alias::new("id"))
            .expr_as(distance, Alias::new("distance"))
            .expr_as(matched_name, Alias::new("matched_name"))
            .expr_as(Expr::val(normalized), Alias::new("normalized"))
            .from(C::EntityName::default().table_ref())
            .and_where(predicate)
            .to_owned()
    }
}

pub struct NameSearch {
    raw: MatchTerm,
    normalized: MatchTerm,
}

impl NameSearch {
    pub fn new(
        keyword: &str,
        mode: NameSearchMode,
    ) -> Result<Self, DatabaseError> {
        let normalized =
            search_key(keyword).db_context("normalize name search keyword")?;
        let raw = MatchTerm {
            lowercase: Func::lower(keyword).into(),
            prefix: mode.uses_prefix(keyword).then(|| {
                Expr::val(format!("{keyword}%").to_lowercase()).into()
            }),
        };
        let normalized = MatchTerm {
            prefix: mode
                .uses_prefix(&normalized)
                .then(|| Func::lower(literal_prefix(&normalized)).into()),
            lowercase: Func::lower(normalized).into(),
        };

        Ok(Self { raw, normalized })
    }

    /// Ranks entities by their strongest original or normalized name match.
    /// The attached name expression carries the original alternative name, or NULL for a primary name.
    pub fn ranked_select<E: EntityTrait, A: ColumnTrait>(
        &self,
        (entity_id, primary_name, primary_key): (
            E::Column,
            E::Column,
            E::Column,
        ),
        (alternative_id, alternative_name, alternative_key): (A, A, A),
    ) -> (Select<E>, SimpleExpr) {
        let primary_match = SimpleExpr::from(Expr::val(None::<String>));
        let alternative_match = SimpleExpr::from(alternative_name.into_expr());
        let mut candidates = self.raw.candidates(
            entity_id,
            primary_name,
            primary_match.clone(),
            false,
        );
        candidates
            .union(
                UnionType::All,
                self.raw.candidates(
                    alternative_id,
                    alternative_name,
                    alternative_match.clone(),
                    false,
                ),
            )
            .union(
                UnionType::All,
                self.normalized.candidates(
                    entity_id,
                    primary_key,
                    primary_match,
                    true,
                ),
            )
            .union(
                UnionType::All,
                self.normalized.candidates(
                    alternative_id,
                    alternative_key,
                    alternative_match,
                    true,
                ),
            );

        let id = Alias::new("id");
        let distance = Alias::new("distance");
        let matched_name = Alias::new("matched_name");
        let normalized = Alias::new("normalized");
        let ranked = Query::select()
            .distinct_on([id.clone()])
            .columns([
                id.clone(),
                distance.clone(),
                matched_name.clone(),
                normalized.clone(),
            ])
            .from_subquery(candidates, Alias::new("candidates"))
            .order_by(id.clone(), Order::Asc)
            .order_by(distance.clone(), Order::Asc)
            .order_by(normalized.clone(), Order::Asc)
            .order_by_with_nulls(
                matched_name.clone(),
                Order::Asc,
                NullOrdering::First,
            )
            .to_owned();

        let ranked_alias = Alias::new("ranked_names");
        let mut select = E::find();
        QueryTrait::query(&mut select)
            .join_subquery(
                JoinType::InnerJoin,
                ranked,
                ranked_alias.clone(),
                entity_id
                    .into_expr()
                    .equals((ranked_alias.clone(), id.clone())),
            )
            .order_by((ranked_alias.clone(), distance), Order::Asc)
            .order_by((ranked_alias.clone(), normalized), Order::Asc)
            .order_by((ranked_alias.clone(), id), Order::Asc);

        (select, Expr::col((ranked_alias, matched_name)).into())
    }
}
