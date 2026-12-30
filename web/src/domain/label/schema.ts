import * as v from "valibot"

import { DateRange } from "~/domain/shared"
import {
	EntityId,
	EntityIdent,
	HttpUrl,
	NewCorrection,
	NewLocalizedName,
	SearchTerms,
} from "~/domain/shared/schema"

export const NewLabel = v.object({
	name: EntityIdent,
	localized_names: v.nullish(v.array(NewLocalizedName)),
	dates: DateRange.Schema,
	founders: v.nullish(v.array(EntityId)),
	search_terms: SearchTerms,
	links: v.nullish(v.array(HttpUrl)),
})
export type NewLabel = v.InferInput<typeof NewLabel>

export const NewLabelCorrection = NewCorrection(NewLabel)
export type NewLabelCorrection = v.InferInput<typeof NewLabelCorrection>
