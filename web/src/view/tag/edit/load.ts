import type { NewTag } from "~/hey-api"
import { vNewTag } from "~/hey-api/valibot.gen"
import { defineCorrectionEditor } from "~/view/correction/editor"
import type { EditReferences } from "~/view/entity/references"

import type { TagFormInput } from "./schema"

export function prepareTagEdit(
	data: NewTag,
	references: EditReferences,
): TagFormInput["data"] {
	return {
		...data,
		short_description: data.short_description ?? undefined,
		description: data.description ?? undefined,
		alt_names: data.alt_names ?? [],
		relations: (data.relations ?? []).map(({ related_tag_id, type }) => ({
			tag: references.tag(related_tag_id),
			type,
		})),
	}
}

export const createTagEditor = defineCorrectionEditor(
	"Tag",
	vNewTag,
	prepareTagEdit,
)
