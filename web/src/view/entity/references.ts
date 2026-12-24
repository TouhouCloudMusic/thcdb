import type {
	ArtistCredit,
	CorrectionEditReferences,
	Language,
	NamedReference,
	NewLocalizedName,
} from "~/hey-api"

function createResolver<T extends { id: number }>(references: T[]) {
	const byId = new Map(references.map((reference) => [reference.id, reference]))
	return (id: number) => {
		const reference = byId.get(id)
		if (!reference) throw new Error(`Missing correction reference #${id}`)
		return reference
	}
}

export function createEditReferences(references: CorrectionEditReferences) {
	return {
		artist: createResolver(references.artists),
		role: createResolver(references.roles),
		song: createResolver(references.songs),
		language: createResolver(references.languages),
		label: createResolver(references.labels),
		event: createResolver(references.events),
		tag: createResolver(references.tags),
	}
}

export type EditReferences = ReturnType<typeof createEditReferences>

export function localizedNames(
	names: NewLocalizedName[] | null | undefined,
	resolveLanguage: (id: number) => Language,
) {
	return (names ?? []).map(({ language_id, name }) => ({
		language: resolveLanguage(language_id),
		name,
	}))
}

export function creditedArtists(
	credits: ArtistCredit[],
	resolveArtist: (id: number) => NamedReference,
) {
	return credits.map(({ artist_id, ...credit }) => ({
		...resolveArtist(artist_id),
		...credit,
	}))
}
