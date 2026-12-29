import * as v from "valibot"

import {
	CatalogNumberInput,
	CreditInput,
	NewLocalizedTitle,
	ReleaseInput,
	TrackInput,
} from "~/domain/release"
import { NewCorrection } from "~/domain/shared/schema"
import { vSimpleEvent, vSimpleLabel } from "~/hey-api/valibot.gen"
import {
	ArtistReference,
	CreditRoleReference,
	LanguageReference,
	referenceSchema,
	SelectedArtists,
	SongReference,
} from "~/view/entity/schema"

const EventReference = referenceSchema(vSimpleEvent.entries)
const LabelReference = referenceSchema(vSimpleLabel.entries)

const localizedTitleSchema = v.pipe(
	v.object({
		...v.omit(NewLocalizedTitle, ["language_id"]).entries,
		language: LanguageReference,
	}),
	v.transform(({ language, ...title }) => ({
		...title,
		language_id: language.id,
	})),
)

const catalogNumberSchema = v.pipe(
	v.object({
		...v.omit(CatalogNumberInput, ["label_id"]).entries,
		label: v.optional(LabelReference),
	}),
	v.transform(({ label, ...catalog }): CatalogNumberInput => ({
		...catalog,
		label_id: label?.id,
	})),
)

const creditSchema = v.pipe(
	v.object({
		...v.omit(CreditInput, ["artist_id", "role_id"]).entries,
		artist: ArtistReference,
		role: CreditRoleReference,
	}),
	v.transform(({ artist, role, ...credit }) => ({
		...credit,
		artist_id: artist.id,
		role_id: role.id,
	})),
)

const trackSchema = v.pipe(
	v.object({
		...v.omit(TrackInput, ["song_id", "artists"]).entries,
		song: SongReference,
		artists: SelectedArtists,
	}),
	v.transform(({ song, ...track }) => ({
		...track,
		song_id: song.id,
	})),
)

const releaseFields = ReleaseInput.pipe[0].entries
const atLeastOneArtist = releaseFields.artists.pipe[1]
const artistsSchema = v.pipe(SelectedArtists, atLeastOneArtist)

const release = v.pipe(
	v.object({
		...releaseFields,
		artists: artistsSchema,
		release_events: v.pipe(
			v.array(EventReference),
			v.transform((events) => events.map((event) => event.id)),
		),
		localized_titles: v.array(localizedTitleSchema),
		catalog_numbers: v.array(catalogNumberSchema),
		credits: v.array(creditSchema),
		tracks: v.array(trackSchema),
	}),
	ReleaseInput.pipe[1],
)

export const ReleaseFormSchema = NewCorrection(release)
export type ReleaseFormInput = v.InferInput<typeof ReleaseFormSchema>
