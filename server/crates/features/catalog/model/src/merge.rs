use domain::text::SearchTerms;
use serde::Serialize;
use three_way::ThreeWay;
use utoipa::ToSchema;

#[cfg(test)]
mod tests;

pub fn merge_search_terms(
    versions: ThreeWay<&SearchTerms>,
) -> Option<SearchTerms> {
    versions
        .map(|terms| &terms[..])
        .merge_ordered()?
        .try_into()
        .ok()
}

#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
pub struct ConflictGroup<F> {
    pub fields: Vec<F>,
}

impl<F, const N: usize> From<[F; N]> for ConflictGroup<F> {
    fn from(fields: [F; N]) -> Self {
        Self {
            fields: fields.into(),
        }
    }
}

pub struct Merge<S, F> {
    pub applied: S,
    pub conflicts: Vec<ConflictGroup<F>>,
}

impl<S, F> Merge<S, F> {
    pub fn run(merge: impl FnOnce(&mut MergeContext<F>) -> S) -> Self {
        let mut context = MergeContext {
            conflicts: Vec::new(),
        };
        let applied = merge(&mut context);
        Self {
            applied,
            conflicts: context.conflicts,
        }
    }
}

pub struct MergeContext<F> {
    conflicts: Vec<ConflictGroup<F>>,
}

impl<F> MergeContext<F> {
    /// Returns the resolved value or records the reported conflict.
    ///
    /// For optional fields, `Some(None)` resolves to an empty value and
    /// `None` indicates a conflict.
    pub fn resolve<T>(
        &mut self,
        result: Result<T, ConflictGroup<F>>,
    ) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(conflict) => {
                self.conflicts.push(conflict);
                None
            }
        }
    }

    /// Records `fields` as one conflict group if `result` is `None`.
    pub fn group<T, const N: usize>(
        &mut self,
        fields: [F; N],
        result: Option<T>,
    ) -> Option<T> {
        self.resolve(result.ok_or_else(|| fields.into()))
    }

    /// Returns true only if the proposal alone changed the selected value.
    ///
    /// Compare linked fields together. For example, a new start date and a
    /// concurrently edited end date may describe an invalid interval.
    pub fn should_use_proposed_value<T: Copy + PartialEq, const N: usize>(
        &mut self,
        fields: [F; N],
        values: ThreeWay<T>,
    ) -> bool {
        let apply = values.merge_value().map(|value| value != values.current);
        self.group(fields, apply).unwrap_or(false)
    }
}
