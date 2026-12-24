import { useLingui } from "@lingui/solid/macro"
import { useMutation, useQueryClient } from "@tanstack/solid-query"

import { showToast } from "~/component/toast"
import { moderateCorrection } from "~/hey-api"
import type { CorrectionDecision, EntityType } from "~/hey-api"
import { moderateCorrectionMutationKey } from "~/hey-api/@tanstack/solid-query.gen"
import {
	refreshCorrectionQueries,
	refreshPublishedEntityQueries,
} from "~/query/correction"
import { getErrorMessage } from "~/utils/getErrorMessage"

class CorrectionConflictError extends Error {
	readonly name = "CorrectionConflictError"
}

type ModerationInput = {
	correctionId: number
	submissionId: number
	entityType: EntityType
	entityId: number
	decision: CorrectionDecision
}

export function useCorrectionModeration() {
	const { t } = useLingui()
	const queryClient = useQueryClient()

	const mutation = useMutation(() => ({
		mutationKey: moderateCorrectionMutationKey(),
		mutationFn: async (input: ModerationInput) => {
			const result = await moderateCorrection({
				path: { id: input.correctionId },
				query: { decision: input.decision, submission_id: input.submissionId },
			})
			if (result.response?.status === 409) throw new CorrectionConflictError()
			if (result.error !== undefined) {
				throw new Error(getErrorMessage(result.error, t`Request failed.`))
			}
			return result.data
		},
		onSettled: async (_response, error, input) => {
			const conflict = error instanceof CorrectionConflictError
			if (error && !conflict) return

			const approving = input.decision === "Approve"
			if (conflict) {
				showToast({
					tone: "error",
					title: t`The correction or the published data changed. Review the latest changes.`,
				})
			} else {
				showToast({
					tone: "success",
					title: approving ? t`Correction approved` : t`Correction closed`,
					description: t`Status updated`,
				})
			}

			return conflict || approving
				? refreshPublishedEntityQueries(queryClient, input)
				: refreshCorrectionQueries(queryClient, input.correctionId)
		},
	}))

	const errorMessage = () => {
		const error = mutation.error
		if (error && !(error instanceof CorrectionConflictError)) {
			return getErrorMessage(error, t`Request failed.`)
		}
	}

	return {
		decide: mutation.mutate,
		isPending: () => mutation.isPending,
		errorMessage,
	}
}
