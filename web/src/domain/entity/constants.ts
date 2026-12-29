import { msg } from "@lingui/core/macro"

import type { EntityType, ReferenceType } from "~/hey-api"

export const ENTITY_TYPE_LABELS = {
	Artist: msg`Artist`,
	Label: msg`Label`,
	Release: msg`Release`,
	Song: msg`Song`,
	Tag: msg`Tag`,
	Event: msg`Event`,
	SongLyrics: msg`Song lyrics`,
	CreditRole: msg`Credit role`,
	Language: msg`Language`,
} satisfies Record<EntityType | ReferenceType, ReturnType<typeof msg>>
