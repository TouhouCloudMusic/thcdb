import type {
	CorrectionEditData,
	CorrectionSubmitResult as ApiCorrectionSubmitResult,
	SubmissionRef,
} from "@thc/api"

export type CorrectionSubmitResult = ApiCorrectionSubmitResult

export type EntityCorrectionMutationParams<
	TData extends { data: object; description: string },
> =
	| { type: "Create"; data: TData }
	| {
			type: "Update"
			id: number
			submission?: SubmissionRef
			data: Pick<TData, "data" | "description">
				& Pick<CorrectionEditData, "baseline_snapshot">
	  }

export function pendingCorrectionRequest<TData extends object>(
	id: number,
	data: TData,
	{ correction_id, submission_id }: SubmissionRef,
) {
	return {
		path: { id, correction_id },
		body: { ...data, submission_id },
	}
}

export function getSubmissionErrorStatus(error: Error) {
	const { cause } = error
	if (typeof cause !== "object" || cause === null || !("statusCode" in cause))
		return
	if (typeof cause.statusCode === "number") return cause.statusCode
}

export function shouldThrowError(error: Error) {
	const status = getSubmissionErrorStatus(error)
	return status !== 400 && status !== 409
}
