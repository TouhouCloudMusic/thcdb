import { useMutation } from "@tanstack/solid-query"
import type { NewCorrectionNewLabel } from "@thc/api"
import { LabelApi } from "@thc/api"
import { Either } from "effect"

import {
	pendingCorrectionRequest,
	shouldThrowError,
} from "../correction/mutation"
import type { EntityCorrectionMutationParams } from "../correction/mutation"
import { toMutationError } from "../shared/error"

type Params = EntityCorrectionMutationParams<NewCorrectionNewLabel>

export const getInstance = () =>
	useMutation(() => ({
		mutationFn: async (params: Params) => {
			if (params.type === "Create") {
				const result = await LabelApi.create({
					body: params.data,
				})
				return Either.match(result, {
					onRight: (message) => message,
					onLeft: (error) => {
						throw toMutationError(error)
					},
				})
			}

			const result =
				params.submission === undefined
					? await LabelApi.upsertCorrection({
							path: { id: params.id },
							body: params.data,
						})
					: await LabelApi.updatePendingCorrection(
							pendingCorrectionRequest(
								params.id,
								params.data,
								params.submission,
							),
						)
			return Either.match(result, {
				onRight: (message) => message,
				onLeft: (error) => {
					throw toMutationError(error)
				},
			})
		},
		mutationKey: ["label::mutate"],
		throwOnError: shouldThrowError,
	}))
