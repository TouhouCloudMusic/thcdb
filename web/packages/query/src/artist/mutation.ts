import { useMutation } from "@tanstack/solid-query"
import type { NewCorrectionNewArtist } from "@thc/api"
import { ArtistApi } from "@thc/api"
import { Either } from "effect"

import {
	pendingCorrectionRequest,
	shouldThrowError,
} from "../correction/mutation"
import type { EntityCorrectionMutationParams } from "../correction/mutation"
import { toMutationError } from "../shared/error"

type Params = EntityCorrectionMutationParams<NewCorrectionNewArtist>

export const getInstance = () =>
	useMutation(() => ({
		mutationFn: async (params: Params) => {
			const result =
				params.type === "Create"
					? await ArtistApi.create({
							body: params.data,
						})
					: params.submission === undefined
						? await ArtistApi.upsertCorrection({
								path: { id: params.id },
								body: params.data,
							})
						: await ArtistApi.updatePendingCorrection(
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
		mutationKey: [`artist::mutate`],
		throwOnError: shouldThrowError,
	}))
