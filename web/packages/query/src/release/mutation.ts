import { useMutation } from "@tanstack/solid-query"
import type { NewCorrectionNewRelease } from "@thc/api"
import { ReleaseApi } from "@thc/api"
import { Either } from "effect"

import {
	pendingCorrectionRequest,
	shouldThrowError,
} from "../correction/mutation"
import type { EntityCorrectionMutationParams } from "../correction/mutation"
import { toMutationError } from "../shared/error"

type Params = EntityCorrectionMutationParams<NewCorrectionNewRelease>

export const getInstance = () =>
	useMutation(() => ({
		mutationFn: async (params: Params) => {
			const result =
				params.type === "Create"
					? await ReleaseApi.create({
							body: params.data,
						})
					: params.submission === undefined
						? await ReleaseApi.update({
								path: { id: params.id },
								body: params.data,
							})
						: await ReleaseApi.updatePendingCorrection(
								pendingCorrectionRequest(
									params.id,
									params.data,
									params.submission,
								),
							)
			return Either.match(result, {
				onRight: (data) => data,
				onLeft: (error) => {
					throw toMutationError(error)
				},
			})
		},
		mutationKey: ["release::mutate"],
		throwOnError: shouldThrowError,
	}))
