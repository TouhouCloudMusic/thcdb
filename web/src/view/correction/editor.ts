import * as v from "valibot"

import { correctionEditPath } from "~/domain/entity/path"
import { getCorrectionEditData } from "~/hey-api"
import type { EntityType } from "~/hey-api"
import { getErrorMessage } from "~/utils/getErrorMessage"
import { createEditReferences } from "~/view/entity/references"
import type { EditReferences } from "~/view/entity/references"

import { createEntityEdit } from "./model"
import type { EntityEdit } from "./model"

type EditResult<Data> =
	| { kind: "Ready"; form: EntityEdit<Data> }
	| { kind: "Unauthorized" }
	| { kind: "Forbidden" }
	| { kind: "NotFound" }

export type CorrectionEditor<Data> = {
	entityId: number
	correctionId: number | undefined
	load: (signal: AbortSignal) => Promise<EditResult<Data>>
}

type PrepareForm<Initial, Data> = (
	initial: Initial,
	references: EditReferences,
) => Data

type EditorFactory<Data> = (
	entityId: number,
	correctionId: number | undefined,
) => CorrectionEditor<Data>

export function defineCorrectionEditor<Initial extends object, Data>(
	entityType: EntityType,
	schema: v.GenericSchema<object, Initial>,
	prepare: PrepareForm<Initial, Data>,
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

			const { initial, references, ...edit } = result.data.data
			const initialData = prepare(
				v.parse(schema, initial),
				createEditReferences(references),
			)

			return {
				kind: "Ready",
				form: createEntityEdit(entityId, edit, initialData),
			}
		},
	})
}
