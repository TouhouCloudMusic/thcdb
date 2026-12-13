import { useMutation } from "@tanstack/solid-query"
import type { NewCorrectionNewSong } from "@thc/api"
import { SongApi } from "@thc/api"
import { Either } from "effect"

import {
	pendingCorrectionRequest,
	shouldThrowError,
} from "../correction/mutation"
import type { EntityCorrectionMutationParams } from "../correction/mutation"
import { toMutationError } from "../shared/error"

type Params = EntityCorrectionMutationParams<NewCorrectionNewSong>

export const getInstance = () =>
	useMutation(() => ({
		mutationFn: async (params: Params) => {
			const result =
				params.type === "Create"
					? await SongApi.create({
							body: params.data,
						})
					: params.submission === undefined
						? await SongApi.update({
								path: { id: params.id },
								body: params.data,
							})
						: await SongApi.updatePendingCorrection(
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
		mutationKey: ["song::mutate"],
		throwOnError: shouldThrowError,
	}))
