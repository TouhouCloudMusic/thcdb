import type { QueryClient } from "@tanstack/solid-query"

import type {
	ArtistCredit,
	NewLocalizedName,
	SimpleArtist,
	SongRef,
} from "~/hey-api"
import {
	findArtistByIdOptions,
	findCreditRoleByIdOptions,
	findEventByIdOptions,
	findLabelByIdOptions,
	findSongByIdOptions,
	findTagByIdOptions,
} from "~/hey-api/@tanstack/solid-query.gen"
import { languageListQueryOptions } from "~/state/language"

function requireReference<T>(value: T | null | undefined, id: number) {
	if (value == null) throw new Error(`Missing correction reference #${id}`)
	return value
}

type NamedReference = Pick<SimpleArtist, "id" | "name">

function namedReferenceLoader(
	refs: NamedReference[],
	load: (id: number) => Promise<{ data: NamedReference | null }>,
) {
	const known = new Map(refs.map((ref) => [ref.id, ref.name]))
	return async (id: number) => {
		const name = known.get(id)
		if (name !== undefined) return { id, name }
		const { data } = await load(id)
		return { id, name: requireReference(data, id).name }
	}
}

export function createReferenceLoader(client: QueryClient) {
	return {
		artist: (refs: NamedReference[]) =>
			namedReferenceLoader(refs, (id) =>
				client.ensureQueryData(findArtistByIdOptions({ path: { id } })),
			),
		role: (refs: NamedReference[]) =>
			namedReferenceLoader(refs, (id) =>
				client.ensureQueryData(findCreditRoleByIdOptions({ path: { id } })),
			),
		event: (refs: NamedReference[]) =>
			namedReferenceLoader(refs, (id) =>
				client.ensureQueryData(findEventByIdOptions({ path: { id } })),
			),
		label: (refs: NamedReference[]) =>
			namedReferenceLoader(refs, (id) =>
				client.ensureQueryData(findLabelByIdOptions({ path: { id } })),
			),
		tag: (refs: NamedReference[]) =>
			namedReferenceLoader(refs, (id) =>
				client.ensureQueryData(findTagByIdOptions({ path: { id } })),
			),
		song: (refs: SongRef[]) => {
			const known = new Map(refs.map((ref) => [ref.id, ref.title]))
			return async (id: number) => {
				const title = known.get(id)
				if (title !== undefined) return { id, title }
				const { data } = await client.ensureQueryData(
					findSongByIdOptions({ path: { id } }),
				)
				return { id, title: requireReference(data, id).title }
			}
		},
		language: async (id: number) => {
			const { data } = await client.ensureQueryData(languageListQueryOptions())
			return requireReference(
				data.find((language) => language.id === id),
				id,
			)
		},
	}
}

export type ReferenceLoader = ReturnType<typeof createReferenceLoader>

export async function localizedNames(
	names: NewLocalizedName[] | null | undefined,
	refs: ReferenceLoader,
) {
	return Promise.all(
		(names ?? []).map(async ({ language_id, name }) => ({
			language: await refs.language(language_id),
			name,
		})),
	)
}

export async function creditedArtists(
	credits: ArtistCredit[],
	findArtist: ReturnType<ReferenceLoader["artist"]>,
) {
	return Promise.all(
		credits.map(async ({ artist_id, ...credit }) => ({
			...(await findArtist(artist_id)),
			...credit,
		})),
	)
}
