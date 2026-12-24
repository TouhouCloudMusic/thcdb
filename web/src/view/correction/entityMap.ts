import { ENTITY_PATH_SEGMENT } from "~/domain/entity/path"
import type { EntityType } from "~/hey-api"

export type EntityDetailType = Exclude<EntityType, "SongLyrics" | "CreditRole">

export function entityDetailRoute(entityType: EntityType) {
	return `/${ENTITY_PATH_SEGMENT[entityType]}/$id` as const
}

export function entityEditRoute(entityType: EntityDetailType) {
	return `/${ENTITY_PATH_SEGMENT[entityType]}/$id/edit` as const
}

export function entityCorrectionsRoute(entityType: EntityDetailType) {
	return `/${ENTITY_PATH_SEGMENT[entityType]}/$id/corrections` as const
}
