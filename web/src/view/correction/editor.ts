import * as v from "valibot"

import { normalizeCreditScope } from "~/domain/release/schema"
import { HttpUrl } from "~/domain/shared/schema"
import type {
	CorrectionEditData,
	EntityType,
	Links,
	NewRelease,
} from "~/hey-api"
import type { JsonValue } from "~/hey-api/core/queryKeySerializer.gen"

export function parseCorrectionEdit<T extends v.GenericSchema<object, object>>(
	schema: T,
	data: CorrectionEditData,
) {
	const basis = v.parse(schema, data.basis)
	switch (data.kind) {
		case "New": {
			return { ...data, basis, description: "" }
		}
		case "Edit": {
			return { ...data, basis, candidate: v.parse(schema, data.candidate) }
		}
		case "Outdated": {
			return { ...data, basis }
		}
	}
}

export type CorrectionEdit = ReturnType<typeof parseCorrectionEdit>

function comparableData(entityType: EntityType, data: object) {
	const fields = { ...data }
	const entity: { links?: Links | null } = fields
	if (entity.links) {
		const urls = entity.links.map((link) =>
			v.is(HttpUrl, link) ? new URL(link).href : link,
		)
		entity.links = [...new Set(urls)]
	}
	if (entityType === "Release") {
		const release: Partial<NewRelease> = fields
		release.credits = release.credits?.map(({ artist_id, role_id, on }) => ({
			artist_id,
			role_id,
			on: normalizeCreditScope(on ?? null),
		}))
	}

	return JSON.stringify(fields, (_key, value: JsonValue | undefined) => {
		if (value == null || (Array.isArray(value) && !value.length))
			return undefined
		if (typeof value === "object" && !Array.isArray(value)) {
			return Object.fromEntries(
				Object.entries(value).sort(([left], [right]) =>
					left.localeCompare(right),
				),
			)
		}
		return value
	})
}

export function correctionSubmissionIssue(
	entityType: EntityType,
	edit: CorrectionEdit,
	submission: { data: object; description: string },
) {
	const data = comparableData(entityType, submission.data)
	if (data === comparableData(entityType, edit.basis)) return "empty"
	if (
		edit.kind === "Edit"
		&& data === comparableData(entityType, edit.candidate)
		&& submission.description === edit.description
	)
		return "duplicate"
}
