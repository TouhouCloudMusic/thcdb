import type * as v from "valibot"

import type { CorrectionMerge } from "~/hey-api"
import type { vCorrectionEditData } from "~/hey-api/valibot.gen"

import type { EntityDetailType } from "./entityMap"

export type ParsedEdit = v.InferOutput<typeof vCorrectionEditData>
export type OutdatedEdit = Extract<ParsedEdit, { kind: "Outdated" }>

export type MergeByEntity = {
	[Entity in EntityDetailType]: Extract<
		CorrectionMerge,
		{ entity_type: Entity }
	>
}

export type EditorEdit<Entity extends EntityDetailType = EntityDetailType> =
	| Exclude<ParsedEdit, { kind: "Outdated" }>
	| (Omit<OutdatedEdit, "merge"> & { merge: MergeByEntity[Entity] })

export type Submission<Data> = {
	data: Data
	description: string
}

export type CorrectionEdit = Pick<
	ParsedEdit,
	"baseline_snapshot" | "references"
>
	& (
		| { kind: "New" }
		| (Exclude<EditorEdit, { kind: "New" }> & {
				onPublishedChanged: (edit: OutdatedEdit) => void
				hasLocalChanges: boolean
		  })
	)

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
	| ({ type: "edit" } & EntityEdit<Partial<Data>>)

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
