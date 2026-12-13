import { msg } from "@lingui/core/macro"
import type { ArrayElement } from "@thc/toolkit/types"

export const ARTIST_TYPES = ["Solo", "Multiple", "Unknown"] as const

export const ARTIST_TYPE_LABELS = {
	Solo: msg`Solo Artist`,
	Multiple: msg`Group`,
	Unknown: msg`Unknown`,
} satisfies Record<ArrayElement<typeof ARTIST_TYPES>, ReturnType<typeof msg>>

export const ARTIST_START_LOCATION_LABELS = {
	Solo: msg`Birthplace`,
	Multiple: msg`Place formed`,
	Unknown: msg`Start Location`,
} satisfies Record<ArrayElement<typeof ARTIST_TYPES>, ReturnType<typeof msg>>
