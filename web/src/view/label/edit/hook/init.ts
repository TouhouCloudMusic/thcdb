import type { DeepPartial } from "@formisch/solid"

import { DateWithPrecision } from "~/domain/shared"
import type { Label, NewLabel } from "~/hey-api"
import type { EntityFormProps } from "~/view/correction/pendingCorrection"
import { localizedNames } from "~/view/entity/references"
import type { ReferenceLoader } from "~/view/entity/references"

import type { LabelFormInput } from "../schema"

export type LabelFormProps = EntityFormProps<Label, LabelFormInput["data"]>

export function toLabelFormInitValue(
	input: LabelFormProps,
): DeepPartial<LabelFormInput> {
	if (input.type === "new") {
		return {
			type: "Create",
			data: {
				localized_names: [],
				founders: [],
				links: [],
			},
		}
	}

	return {
		type: "Update",
		description: input.edit.description,
		data: input.initialData,
	}
}

export async function prepareLabelEdit(
	data: NewLabel,
	label: Label,
	refs: ReferenceLoader,
) {
	const [localized_names, founders] = await Promise.all([
		localizedNames(data.localized_names, refs),
		Promise.all((data.founders ?? []).map(refs.artist(label.founders))),
	])

	return {
		...data,
		localized_names,
		founders,
		founded_date: DateWithPrecision.toInput(data.founded_date),
		dissolved_date: DateWithPrecision.toInput(data.dissolved_date),
		links: data.links ?? [],
	}
}
