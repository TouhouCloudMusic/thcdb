import * as v from "valibot"

import { ENTITY_IDENT_MAX_LEN, ENTITY_IDENT_MIN_LEN } from "~/constant/server"

const i32_MAX = 2_147_483_647

export const EntityId = v.pipe(
	v.number(),
	v.integer(),
	v.minValue(1),
	v.maxValue(i32_MAX),
)

export const EntityId_fromStr = v.safeParser(
	v.pipe(v.string(), v.transform(Number), EntityId),
)

export const NonBlankString = v.pipe(
	v.string(),
	v.regex(/\P{White_Space}/u, "Must contain a non-whitespace character"),
)

export const EntityIdent = v.pipe(
	NonBlankString,
	v.minLength(ENTITY_IDENT_MIN_LEN),
	v.maxLength(ENTITY_IDENT_MAX_LEN),
)

export const HttpUrl = v.pipe(
	v.string(),
	v.url(),
	v.regex(/^[Hh][Tt][Tt][Pp][Ss]?:\/\//u, "URL must use HTTP or HTTPS"),
)

function trimUnicodeWhitespace(value: string) {
	return value.replaceAll(/^\p{White_Space}+|\p{White_Space}+$/gu, "")
}

const locationField = v.nullish(
	v.pipe(NonBlankString, v.transform(trimUnicodeWhitespace)),
)
export const Location = v.pipe(
	v.object({
		country: locationField,
		province: locationField,
		city: locationField,
	}),
	v.transform((location) =>
		Object.values(location).some((value) => value != null)
			? location
			: undefined,
	),
)
export type Location = v.InferInput<typeof Location>

export const DatePrecision = v.union(
	(["Day", "Month", "Year"] as const).map((x) => v.literal(x)),
)
export type DatePrecision = v.InferInput<typeof DatePrecision>

export const NewLocalizedName = v.object({
	language_id: v.message(EntityId, "Language not selected"),
	name: v.message(EntityIdent, "Name is required and must be non-empty"),
})

export const Year = v.pipe(v.number(), v.integer())

export const CorrectionType = v.union([
	v.literal("Create"),
	v.literal("Update"),
	v.literal("Delete"),
])

export type CorrectionType = v.InferInput<typeof CorrectionType>

export function NewCorrection<T extends v.GenericSchema>(schema: T) {
	return v.object({
		data: schema,
		description: v.string(),
		type: CorrectionType,
	})
}

export type NewCorrection<T> = {
	data: T
	description: string
	type: CorrectionType
}
