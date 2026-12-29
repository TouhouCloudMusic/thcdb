import * as v from "valibot"

import type { MergedTag } from "~/hey-api"
import { vMergedTag } from "~/hey-api/valibot.gen"
import { defineCorrectionEditor } from "~/view/correction/editor"
import type { EditReferences } from "~/view/entity/references"

import type { TagFormInput } from "./schema"

function prepareTagEdit(
	{ alternative_names, relations, ...fields }: MergedTag,
	references: EditReferences,
): Partial<TagFormInput["data"]> {
	return {
		...fields,
		alternative_names: alternative_names ?? [],
		relations: (relations ?? []).map(({ related_tag_id, type }) => ({
			tag: references.tag(related_tag_id),
			type,
		})),
	}
}

export const createTagEditor = defineCorrectionEditor(
	"Tag",
	v.required(vMergedTag),
	prepareTagEdit,
)
