import { Nil } from "@thc/toolkit/data"
import * as v from "valibot"

import { DateWithPrecision } from "~/domain/shared"
import { ArtistCredits } from "~/domain/shared/artistCredit"
import {
	EntityId,
	EntityIdent,
	HttpUrl,
	NewCorrection,
} from "~/domain/shared/schema"

import { RELEASE_TYPES } from "./constants"

export const ReleaseType = v.union(RELEASE_TYPES.map((x) => v.literal(x)))
export type ReleaseType = v.InferInput<typeof ReleaseType>

export const NewLocalizedTitle = v.object({
	language_id: EntityId,
	title: EntityIdent,
})
export type NewLocalizedTitle = v.InferInput<typeof NewLocalizedTitle>

export const CatalogNumberInput = v.object({
	catalog_number: v.string(),
	label_id: v.nullish(EntityId),
})
export type CatalogNumberInput = v.InferInput<typeof CatalogNumberInput>

export const TrackIndex = v.pipe(
	v.number(),
	v.integer(),
	v.minValue(0),
	v.maxValue(32_767),
)

export function normalizeCreditScope(indices: number[] | null) {
	if (!indices?.length) return null
	return [...new Set(indices)].sort((a, b) => a - b)
}

export const CreditScope = v.pipe(
	v.nullish(v.array(TrackIndex), null),
	v.transform(normalizeCreditScope),
	v.nullable(v.tupleWithRest([TrackIndex], TrackIndex)),
)
export type CreditScope = v.InferOutput<typeof CreditScope>

export const CreditInput = v.object({
	artist_id: EntityId,
	role_id: EntityId,
	on: CreditScope,
})
export type CreditInput = v.InferInput<typeof CreditInput>

export const DiscInput = v.object({
	id: v.nullish(EntityId),
	name: v.nullish(v.string()),
})
export type DiscInput = v.InferInput<typeof DiscInput>

export const TrackInput = v.object({
	id: v.nullish(EntityId),
	artists: ArtistCredits,
	disc_index: v.number(),
	display_title: v.nullish(v.string()),
	duration: v.nullish(v.number()),
	song_id: EntityId,
	track_number: v.nullish(v.string()),
})
export type TrackInput = v.InferInput<typeof TrackInput>

export const ReleaseInput = v.pipe(
	v.object({
		title: EntityIdent,
		release_type: ReleaseType,
		release_date: v.undefinedable(DateWithPrecision.Schema),
		recording_date_start: v.undefinedable(DateWithPrecision.Schema),
		recording_date_end: v.undefinedable(DateWithPrecision.Schema),
		localized_titles: v.array(NewLocalizedTitle),
		artists: v.pipe(ArtistCredits, v.minLength(1, "Release must have artists")),
		events: v.array(EntityId),
		catalog_nums: v.array(CatalogNumberInput),
		credits: v.array(CreditInput),
		discs: v.array(DiscInput),
		tracks: v.array(TrackInput),
		links: v.array(HttpUrl),
	}),
	v.forward(
		v.check(
			({ credits, tracks }) =>
				credits.every(({ on }) =>
					Nil.mapOr(
						true,
						(indices) => indices.every((index) => index < tracks.length),
						on,
					),
				),
			"Credit track index is out of bounds",
		),
		["credits"],
	),
)
export type ReleaseInput = v.InferInput<typeof ReleaseInput>

export const NewReleaseCorrection = NewCorrection(ReleaseInput)
export type NewReleaseCorrection = v.InferInput<typeof NewReleaseCorrection>
