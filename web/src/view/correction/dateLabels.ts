import { msg } from "@lingui/core/macro"

import type { EntityType } from "~/hey-api"

export const RECORDING_PERIOD = msg`Recording period`

export function datesLabel(entityType: EntityType | undefined) {
	if (entityType === "Label") return msg`Founding and dissolution dates`
	if (entityType === "Event") return msg`Event dates`
	return msg`Start and end dates`
}
