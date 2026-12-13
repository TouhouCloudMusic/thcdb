import { getInput, insert, remove, setInput, swap } from "@formisch/solid"
import type { FieldStore } from "@formisch/solid"
import type { SimpleArtist } from "@thc/api"
import { batch } from "solid-js"

import type { ReleaseFormStore } from "./comp/types"
import type { ReleaseFormSchema } from "./schema"

type ArtistsField = FieldStore<
	typeof ReleaseFormSchema,
	["data", "tracks", number, "artists"]
>

export type ReleaseTracksModel = ReturnType<typeof createReleaseTracksModel>

function hasArtist(field: ArtistsField, id: number) {
	return field.input.some((artist) => artist.id === id)
}

export function createReleaseTracksModel(form: ReleaseFormStore) {
	const removeArtist = (field: ArtistsField, id: number) => {
		const at = field.input.findIndex((artist) => artist.id === id)
		if (at !== -1) remove(form, { path: field.path, at })
	}

	const addArtist = (field: ArtistsField, artist: SimpleArtist) => {
		if (hasArtist(field, artist.id)) return
		insert(form, { path: field.path, initialInput: artist })
	}

	const addTrack = (discIndex: number) =>
		insert(form, {
			path: ["data", "tracks"],
			initialInput: { disc_index: discIndex },
		})

	const swapDiscs = (first: number, second: number) => {
		const tracks = getInput(form, { path: ["data", "tracks"] })
		batch(() => {
			swap(form, { path: ["data", "discs"], at: first, and: second })
			for (const [index, track] of tracks.entries()) {
				const disc = track.disc_index
				if (disc === first || disc === second) {
					setInput(form, {
						path: ["data", "tracks", index, "disc_index"],
						input: disc === first ? second : first,
					})
				}
			}
		})
	}

	const swapTracks = (first: number, second: number) => {
		const credits = getInput(form, { path: ["data", "credits"] })
		batch(() => {
			swap(form, { path: ["data", "tracks"], at: first, and: second })
			for (const [index, { on }] of credits.entries()) {
				if (!on || on.includes(first) === on.includes(second)) continue
				setInput(form, {
					path: ["data", "credits", index, "on"],
					input: on
						.map((track) =>
							track === first ? second : track === second ? first : track,
						)
						.sort((a, b) => a - b),
				})
			}
		})
	}

	return { addTrack, swapDiscs, swapTracks, hasArtist, addArtist, removeArtist }
}

export function removeTrack(form: ReleaseFormStore, removedIndex: number) {
	const credits = getInput(form, { path: ["data", "credits"] })

	batch(() => {
		for (
			let creditIndex = credits.length - 1;
			creditIndex >= 0;
			creditIndex -= 1
		) {
			const credit = credits[creditIndex]!
			if (!credit.on?.length) continue

			const remainingTracks = credit.on
				.filter((index) => index !== removedIndex)
				.map((index) => (index > removedIndex ? index - 1 : index))

			if (remainingTracks.length === 0) {
				remove(form, { path: ["data", "credits"], at: creditIndex })
			} else {
				setInput(form, {
					path: ["data", "credits", creditIndex, "on"],
					input: remainingTracks,
				})
			}
		}
		remove(form, { path: ["data", "tracks"], at: removedIndex })
	})
}
