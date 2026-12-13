import type { DeepPartial } from "@formisch/solid"

import type { NewTag, Tag } from "~/hey-api"
import type { EntityFormProps } from "~/view/correction/pendingCorrection"
import type { ReferenceLoader } from "~/view/entity/references"

import type { TagFormInput } from "../schema"

export type TagFormProps = EntityFormProps<Tag, TagFormInput["data"]>

export function toTagFormInitValue(
	input: TagFormProps,
): DeepPartial<TagFormInput> {
	return input.type === "new"
		? {
				type: "Create",
				data: {
					alt_names: [],
					relations: [],
				},
			}
		: {
				type: "Update",
				description: input.edit.description,
				data: input.initialData,
			}
}

export async function prepareTagEdit(
	data: NewTag,
	tag: Tag,
	refs: ReferenceLoader,
) {
	const findTag = refs.tag((tag.relations ?? []).map((r) => r.tag))

	return {
		...data,
		short_description: data.short_description ?? undefined,
		description: data.description ?? undefined,
		alt_names: data.alt_names ?? [],
		relations: await Promise.all(
			(data.relations ?? []).map(async ({ related_tag_id, type }) => ({
				tag: await findTag(related_tag_id),
				type,
			})),
		),
	}
}
