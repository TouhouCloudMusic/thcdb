import type { CorrectionEditData, CorrectionEditMode } from "~/hey-api"

export type Submission<Data> = {
	data: Data
	description: string
}

export type CorrectionEdit = CorrectionEditMode
	& Pick<CorrectionEditData, "baseline_snapshot">

type EditTarget = {
	entityId: number
	edit: CorrectionEdit
}

export type SubmissionTarget = { type: "new" } | ({ type: "edit" } & EditTarget)

export type EntityEdit<Data> = EditTarget & {
	initialInput: Submission<Data>
}

export type EntityFormProps<Data> =
	| { type: "new" }
	| ({ type: "edit" } & EntityEdit<Data>)

export function createEntityEdit<Data>(
	entityId: number,
	edit: CorrectionEdit,
	data: Data,
): EntityEdit<Data> {
	return {
		entityId,
		edit,
		initialInput: {
			description: edit.kind === "New" ? "" : edit.description,
			data,
		},
	}
}
