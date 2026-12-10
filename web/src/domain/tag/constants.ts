import { msg } from "@lingui/core/macro"

export const TAG_TYPES = ["Descriptor", "Genre", "Movement", "Scene"] as const

export const TAG_TYPE_LABELS = {
	Descriptor: msg`Descriptor`,
	Genre: msg`Genre`,
	Movement: msg`Movement`,
	Scene: msg`Scene`,
}

export const PRIMARY_TAG_RELEVANCE_THRESHOLD = 2
