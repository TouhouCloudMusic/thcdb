import { useMutation, useQueryClient } from "@tanstack/solid-query"
import type { MutationOptions } from "@tanstack/solid-query"
import { createMemo } from "solid-js"
import * as v from "valibot"

import { correctionEditPath } from "~/domain/entity/path"
import { previewCorrection } from "~/hey-api"
import type {
	CorrectionEditData,
	CorrectionEditReferences,
	DataCorrectionSubmitResult,
} from "~/hey-api"
import {
	vError,
	vPreviewCorrectionRequest,
	vSubmissionConflict,
	vSubmissionValidationError,
} from "~/hey-api/valibot.gen"
import {
	refreshCorrectionQueries,
	refreshPublishedEntityQueries,
} from "~/query/correction"

import type { EntityDetailType } from "../entityMap"
import type { Submission, SubmissionTarget } from "../model"

const SubmissionProblem = v.union([
	vSubmissionValidationError,
	vSubmissionConflict,
])

export type SubmissionError =
	| Exclude<
			v.InferOutput<typeof SubmissionProblem>,
			{ kind: "PublishedChanged" | "InvalidReferences" }
	  >
	| { kind: "PreviewFailed"; message?: string }

function submissionError(error: unknown) {
	const problem = v.safeParse(SubmissionProblem, error)
	if (
		problem.success
		&& problem.output.kind !== "PublishedChanged"
		&& problem.output.kind !== "InvalidReferences"
	)
		return problem.output
}

type SubmissionMutation<Variables> = () => Pick<
	MutationOptions<DataCorrectionSubmitResult, unknown, Variables>,
	"mutationFn" | "mutationKey"
>

type Proposal<Data extends object> = Submission<Data>
	& Pick<CorrectionEditData, "baseline_snapshot">

export type SubmissionMutations<Data extends object> = {
	create: SubmissionMutation<{ body: Submission<Data> }>
	submit: SubmissionMutation<{
		path: { id: number }
		body: Proposal<Data>
	}>
	update: SubmissionMutation<{
		path: { id: number; correction_id: number }
		body: Proposal<Data> & { submission_id: number }
	}>
}

export function createSubmission<Data extends object>(
	entityType: EntityDetailType,
	target: SubmissionTarget,
	mutations: SubmissionMutations<Data>,
	reportInvalid: (references: CorrectionEditReferences) => void,
) {
	const queryClient = useQueryClient()
	const onSuccess = ({ data }: DataCorrectionSubmitResult) => {
		if (target.type === "new") {
			return refreshPublishedEntityQueries(queryClient, {
				entityType,
				entityId: data.entity_id,
				correctionId: data.correction_id,
			})
		}
		return refreshCorrectionQueries(queryClient, data.correction_id)
	}

	const onError = async (error: unknown) => {
		const conflict = v.safeParse(SubmissionProblem, error)
		if (!conflict.success) return
		const { output } = conflict
		if (output.kind === "InvalidReferences") {
			reportInvalid(output.references)
			return
		}
		if (
			output.kind !== "PublishedChanged"
			&& output.kind !== "SubmissionChanged"
		)
			return
		if (
			output.kind === "PublishedChanged"
			&& target.type === "edit"
			&& target.edit.kind !== "New"
		) {
			const { edit } = output
			if (edit.kind !== "Outdated")
				throw new Error("PublishedChanged requires an outdated correction")
			target.edit.onPublishedChanged(edit)
		}
		await refreshCorrectionQueries(queryClient, output.correction_id)
	}

	const useOperation = <Variables>(
		options: SubmissionMutation<Variables>,
		request: (input: Submission<Data>) => Variables,
	) => {
		const mutation = useMutation(() => ({
			...options(),
			throwOnError: (error) => !v.is(SubmissionProblem, error),
			onError,
			onSuccess,
		}))

		const error = createMemo(() => submissionError(mutation.error))
		return {
			correctionId: () => mutation.data?.data.correction_id,
			isPending: () => mutation.isPending,
			isSuccess: () => mutation.isSuccess,
			submissionError: error,
			preview: undefined,
			reset: mutation.reset,
			submit: (input: Submission<Data>) => mutation.mutate(request(input)),
		}
	}

	if (target.type === "new") {
		return useOperation(mutations.create, ({ data, description }) => ({
			body: { data, description },
		}))
	}

	const { entityId: id, edit } = target
	const { baseline_snapshot } = edit
	if (edit.kind === "New") {
		return useOperation(mutations.submit, ({ data, description }) => ({
			path: { id },
			body: { data, description, baseline_snapshot },
		}))
	}

	const { correction_id, submission_id } = edit.submission
	const request = ({ data, description }: Submission<Data>) => ({
		path: { id, correction_id },
		body: {
			data,
			description,
			baseline_snapshot,
			submission_id: Number(submission_id),
		},
	})
	const update = useOperation(mutations.update, request)
	if (edit.kind === "Edit") return update

	const preview = useMutation(() => ({
		onError,
		throwOnError: false,
		async mutationFn(input: Submission<Data>) {
			const { body } = request(input)
			const result = await previewCorrection({
				path: correctionEditPath(entityType, id),
				body: {
					...body,
					correction_id,
					data: v.parse(vPreviewCorrectionRequest.entries.data, body.data),
				},
				throwOnError: true,
			})
			return { changes: result.data.data, input }
		},
	}))

	const error = createMemo<SubmissionError | undefined>(() => {
		if (!preview.isError) return update.submissionError()
		const problem = submissionError(preview.error)
		if (problem || v.is(SubmissionProblem, preview.error)) return problem
		const failure = v.safeParse(vError, preview.error)
		return {
			kind: "PreviewFailed",
			message: failure.success ? failure.output.message : undefined,
		}
	})
	const confirmation = createMemo(() => {
		const draft = preview.data
		if (!draft) return
		return {
			entityType,
			changes: draft.changes,
			description: draft.input.description,
			cancel: preview.reset,
			confirm: () => {
				preview.reset()
				update.submit(draft.input)
			},
		}
	})

	return {
		...update,
		isPending: () => update.isPending() || preview.isPending,
		submissionError: error,
		submit(input: Submission<Data>) {
			update.reset()
			preview.mutate(input)
		},
		preview: { confirmation, isUpdating: update.isPending },
	}
}
