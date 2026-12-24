import { useMutation, useQueryClient } from "@tanstack/solid-query"
import type { MutationOptions } from "@tanstack/solid-query"
import { createMemo } from "solid-js"
import * as v from "valibot"

import type { CorrectionEditData, DataCorrectionSubmitResult } from "~/hey-api"
import {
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

export type SubmissionError = v.InferOutput<typeof SubmissionProblem>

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

	const useOperation = <Variables>(
		options: SubmissionMutation<Variables>,
		request: (input: Submission<Data>) => Variables,
	) => {
		const mutation = useMutation(() => ({
			...options(),
			throwOnError: (error) => !v.is(SubmissionProblem, error),
			onSuccess,
			async onError(error) {
				const conflict = v.safeParse(vSubmissionConflict, error)
				if (conflict.success) {
					await refreshCorrectionQueries(
						queryClient,
						conflict.output.correction_id,
					)
				}
			},
		}))
		const submissionError = createMemo(() => {
			const problem = v.safeParse(SubmissionProblem, mutation.error)
			if (problem.success) return problem.output
		})

		return {
			correctionId: () => mutation.data?.data.correction_id,
			isPending: () => mutation.isPending,
			isSuccess: () => mutation.isSuccess,
			submissionError,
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
	return useOperation(mutations.update, ({ data, description }) => ({
		path: { id, correction_id },
		body: { data, description, baseline_snapshot, submission_id },
	}))
}
