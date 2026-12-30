import * as v from "valibot"

import { DateRange } from "~/domain/shared"
import type { NewLabel } from "~/hey-api"
import { vNewLabel } from "~/hey-api/valibot.gen"
import { defineCorrectionEditor } from "~/view/correction/editor"
import { localizedNames } from "~/view/entity/references"
import type { EditReferences } from "~/view/entity/references"
import { StoredLinks } from "~/view/entity/schema"

import type { LabelFormInput } from "./schema"

function prepareLabelEdit(
	data: Partial<NewLabel>,
	references: EditReferences,
): Partial<LabelFormInput["data"]> {
	return {
		...data,
		search_terms: data.search_terms ?? undefined,
		localized_names: localizedNames(data.localized_names, references.language),
		founders: (data.founders ?? []).map(references.artist),
		dates: DateRange.toInput(data.dates),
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
