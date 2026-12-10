import { msg } from "@lingui/core/macro"

import type { SongRelationType } from "~/hey-api"

export const SONG_RELATION_TYPE_LABELS = {
	Derived: msg`Derived`,
	Arrangement: msg`Arrangement`,
	Cover: msg({ message: "Cover", context: "Song relation type" }),
	Remix: msg`Remix`,
	Live: msg`Live`,
	Instrumental: msg`Instrumental`,
	Medley: msg`Medley`,
} satisfies Record<SongRelationType, ReturnType<typeof msg>>
