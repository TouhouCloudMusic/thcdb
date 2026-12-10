import { msg } from "@lingui/core/macro"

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
} satisfies Record<(typeof RELEASE_TYPES)[number], ReturnType<typeof msg>>
