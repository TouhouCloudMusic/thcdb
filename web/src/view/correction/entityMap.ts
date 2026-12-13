import type { EntityCorrectionsData, EntityType } from "~/hey-api"

export type EntityDetailType = Exclude<EntityType, "SongLyrics" | "CreditRole">

const ENTITY_PATH_SEGMENT = {
	Artist: "artist",
	Label: "label",
	Release: "release",
	Song: "song",
	Tag: "tag",
	Event: "event",
	SongLyrics: "song-lyrics",
	CreditRole: "credit-role",
} as const satisfies Record<
	EntityType,
	EntityCorrectionsData["path"]["entity_type"]
>

export function entityPath(entityType: EntityType, id: number) {
	return { entity_type: ENTITY_PATH_SEGMENT[entityType], id }
}

export function correctionEditPath(entityType: EntityType, entityId: number) {
	return { entity_type: ENTITY_PATH_SEGMENT[entityType], entity_id: entityId }
}

export function entityDetailRoute(entityType: EntityType) {
	return `/${ENTITY_PATH_SEGMENT[entityType]}/$id` as const
}

export function entityEditRoute(entityType: EntityDetailType) {
	return `/${ENTITY_PATH_SEGMENT[entityType]}/$id/edit` as const
}

export function entityCorrectionsRoute(entityType: EntityDetailType) {
	return `/${ENTITY_PATH_SEGMENT[entityType]}/$id/corrections` as const
}
