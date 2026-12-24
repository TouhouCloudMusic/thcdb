import * as v from "valibot"

import { DateWithPrecision } from "~/domain/shared"
import type { NewLabel } from "~/hey-api"
import { vNewLabel } from "~/hey-api/valibot.gen"
import { defineCorrectionEditor } from "~/view/correction/editor"
import { localizedNames } from "~/view/entity/references"
import type { EditReferences } from "~/view/entity/references"
import { StoredLinks } from "~/view/entity/schema"

import type { LabelFormInput } from "./schema"

export function prepareLabelEdit(
	data: NewLabel,
	references: EditReferences,
): LabelFormInput["data"] {
	return {
		...data,
		localized_names: localizedNames(data.localized_names, references.language),
		founders: (data.founders ?? []).map(references.artist),
		founded_date: DateWithPrecision.toInput(data.founded_date),
		dissolved_date: DateWithPrecision.toInput(data.dissolved_date),
		links: data.links ?? [],
	}
}

const LabelEditSchema = v.object({
	...vNewLabel.entries,
	links: v.nullish(StoredLinks),
})

export const createLabelEditor = defineCorrectionEditor(
	"Label",
	LabelEditSchema,
	prepareLabelEdit,
)
