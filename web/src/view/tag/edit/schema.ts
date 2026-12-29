import * as v from "valibot"

import { NewCorrection } from "~/domain/shared/schema"
import { NewTag, NewTagRelation } from "~/domain/tag"
import { vTagRef } from "~/hey-api/valibot.gen"
import { referenceSchema } from "~/view/entity/schema"

const tag = referenceSchema({ name: vTagRef.entries.name })

const TagRelation = v.pipe(
	v.object({
		tag: v.message(tag, "Tag not selected"),
		type: NewTagRelation.entries.type,
	}),
	v.transform((relation) => ({
		related_tag_id: relation.tag.id,
		type: relation.type,
	})),
)

export const TagFormSchema = NewCorrection(
	v.object({
		...NewTag.entries,
		relations: v.optional(v.array(TagRelation)),
	}),
)

export type TagFormInput = v.InferInput<typeof TagFormSchema>
