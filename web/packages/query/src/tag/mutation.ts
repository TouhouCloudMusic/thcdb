import { useMutation } from "@tanstack/solid-query"
import type { NewCorrectionNewTag } from "@thc/api"
import { TagApi } from "@thc/api"
import { Either } from "effect"

import {
	pendingCorrectionRequest,
	shouldThrowError,
} from "../correction/mutation"
import type { EntityCorrectionMutationParams } from "../correction/mutation"
import { toMutationError } from "../shared/error"

type Params = EntityCorrectionMutationParams<NewCorrectionNewTag>

export const getInstance = () =>
	useMutation(() => ({
		mutationFn: async (params: Params) => {
			const result =
				params.type === "Create"
					? await TagApi.create({
							body: params.data,
						})
					: params.submission === undefined
						? await TagApi.upsertCorrection({
								path: { id: params.id },
								body: params.data,
							})
						: await TagApi.updatePendingCorrection(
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
		mutationKey: ["tag::mutate"],
		throwOnError: shouldThrowError,
	}))
