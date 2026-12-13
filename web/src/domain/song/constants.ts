import { msg } from "@lingui/core/macro"

import type { SongRelationDirection, SongRelationType } from "~/hey-api"

export const SONG_RELATION_DIRECTIONS = [
	"Derived",
	"Source",
] as const satisfies readonly SongRelationDirection[]

export const SONG_RELATION_GROUP_LABELS = {
	Derived: msg`Based on`,
	Source: msg`Derived versions`,
} satisfies Record<SongRelationDirection, ReturnType<typeof msg>>

export const SONG_RELATION_TYPE_LABELS = {
	Derived: msg`Derived`,
	Arrangement: msg`Arrangement`,
	Cover: msg({ message: "Cover", context: "Song relation type" }),
	Remix: msg`Remix`,
	Live: msg`Live`,
	Instrumental: msg`Instrumental`,
	Medley: msg`Medley`,
} satisfies Record<SongRelationType, ReturnType<typeof msg>>
