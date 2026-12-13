import { createForm, reset as resetForm, useField } from "@formisch/solid"
import type { DeepPartial } from "@formisch/solid"
import type { ArtistType } from "@thc/api"
import { batch, createContext } from "solid-js"

import { assertContext } from "~/utils/solid/assertContext"

import { ArtistFormSchema } from "./schema"
import type { ArtistFormInput } from "./schema"

export function createArtistFormController(options: {
	artistId: number | undefined
	initialInput: DeepPartial<ArtistFormInput>
}) {
	const formStore = createForm({
		schema: ArtistFormSchema,
		initialInput: options.initialInput,
	})
	const artistType = useField(formStore, { path: ["data", "artist_type"] })
	const memberships = useField(formStore, { path: ["data", "memberships"] })
	const drafts: Record<"Solo" | "Multiple", typeof memberships.input> = {
		Solo: [],
		Multiple: [],
	}

	const changeArtistType = (next: ArtistType | undefined) => {
		const previous = artistType.input
		if (previous === next) return

		if (previous && previous !== "Unknown") drafts[previous] = memberships.input

		const nextMemberships = next && next !== "Unknown" ? drafts[next] : []
		batch(() => {
			artistType.onInput(next)
			resetForm(formStore, { path: memberships.path })
			memberships.onInput([])
			if (nextMemberships.length > 0) memberships.onInput(nextMemberships)
		})
	}

	const reset = () => {
		drafts.Solo = []
		drafts.Multiple = []
		resetForm(formStore)
	}

	return {
		get artistId() {
			return options.artistId
		},
		formStore,
		artistType,
		changeArtistType,
		reset,
	}
}

export type ArtistFormController = ReturnType<typeof createArtistFormController>

const ArtistEditFormContext = createContext<ArtistFormController>()
export const ArtistFormProvider = ArtistEditFormContext.Provider
export const useArtistForm = () => assertContext(ArtistEditFormContext)
