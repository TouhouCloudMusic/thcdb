import { msg } from "@lingui/core/macro"
import type { ArrayElement } from "@thc/toolkit/types"

export const RELEASE_TYPES = [
	"Album",
	"Ep",
	"Single",
	"Compilation",
	"Demo",
	"Other",
] as const

export const RELEASE_TYPE_LABELS = {
	Album: msg`Album`,
	Ep: msg`EP`,
	Single: msg`Single`,
	Compilation: msg`Compilation`,
	Demo: msg`Demo`,
	Other: msg`Other`,
} satisfies Record<ArrayElement<typeof RELEASE_TYPES>, ReturnType<typeof msg>>
