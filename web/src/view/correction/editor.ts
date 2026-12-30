import * as v from "valibot"

import { correctionEditPath } from "~/domain/entity/path"
import { getCorrectionEditData } from "~/hey-api"
import { vGetCorrectionEditDataResponse } from "~/hey-api/valibot.gen"
import { getErrorMessage } from "~/utils/getErrorMessage"
import { createEditReferences } from "~/view/entity/references"
import type { EditReferences } from "~/view/entity/references"

import type { EntityDetailType } from "./entityMap"
import type { EditorEdit, MergeByEntity, ParsedEdit } from "./model"

type EditResult =
	| {
			kind: "Ready"
			edit: ParsedEdit
			hasLocalChanges: boolean
	  }
	| { kind: "Unauthorized" }
	| { kind: "Forbidden" }
	| { kind: "NotFound" }

export type CorrectionEditor<Data> = {
	entityId: number
	correctionId: number | undefined
	load: (signal: AbortSignal) => Promise<EditResult>
	prepare: (edit: ParsedEdit) => { edit: EditorEdit; data: Data }
}

type PrepareForm<Initial, Data> = (
	initial: Initial,
	references: EditReferences,
) => Data

type EditorFactory<Data> = (
	entityId: number,
	correctionId: number | undefined,
) => CorrectionEditor<Data>

function assertEditorEdit<Entity extends EntityDetailType>(
	edit: ParsedEdit,
	entityType: Entity,
): asserts edit is EditorEdit<Entity> {
	if (edit.kind === "Outdated" && edit.merge.entity_type !== entityType) {
		throw new Error(
			`Expected a ${entityType} merge, got ${edit.merge.entity_type}`,
		)
	}
}

function mergedFields<Merge extends MergeByEntity[EntityDetailType]>(
	merge: Merge,
): Merge["merged"] {
	for (const { fields } of merge.conflicts) {
		if (fields.some((field) => field === "search_terms")) {
			return { ...merge.merged, search_terms: [] }
		}
	}

	return merge.merged
}

export function defineCorrectionEditor<
	Entity extends EntityDetailType,
	Initial extends object,
	Data,
>(
	entityType: Entity,
	schema: v.GenericSchema<object, Initial>,
	prepare: PrepareForm<Initial | MergeByEntity[Entity]["merged"], Data>,
): EditorFactory<Data> {
	return (entityId, correctionId) => ({
		entityId,
		correctionId,
		async load(signal) {
			const result = await getCorrectionEditData({
				path: correctionEditPath(entityType, entityId),
				query: { correction_id: correctionId },
				signal,
			})

			if (result.data === undefined) {
				const status = result.response?.status
				if (status === 401) return { kind: "Unauthorized" }
				if (status === 403) return { kind: "Forbidden" }
				if (status === 404) return { kind: "NotFound" }

				throw new Error(getErrorMessage(result.error), { cause: result.error })
			}

			const { data } = v.parse(vGetCorrectionEditDataResponse, result.data)
			return { kind: "Ready", edit: data, hasLocalChanges: false }
		},
		prepare(edit) {
			assertEditorEdit(edit, entityType)
			const useBaseline =
				edit.kind === "New" && entityType !== "Artist" && entityType !== "Song"
			const initial =
				edit.kind === "Outdated"
					? mergedFields<MergeByEntity[Entity]>(edit.merge)
					: v.parse(schema, useBaseline ? edit.baseline_snapshot : edit.initial)
			return {
				edit,
				data: prepare(initial, createEditReferences(edit.references)),
			}
		},
	})
}
