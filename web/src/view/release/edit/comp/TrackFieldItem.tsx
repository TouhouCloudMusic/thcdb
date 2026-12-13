import {
	getDeepErrorEntries,
	getInput,
	move,
	useField,
	useFieldArray,
} from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { SimpleArtist, SongRef } from "@thc/api"
import { Cross1Icon, Pencil1Icon, PlusIcon } from "@thc/icons/radix"
import { For, Show } from "solid-js"

import { Button } from "~/component/atomic/button"
import { FormComp } from "~/component/atomic/form"
import { InputField } from "~/component/atomic/form/Input"
import {
	ArtistCreditRow,
	artistListErrors,
} from "~/component/form/ArtistCreditRow"
import { ReorderButtons } from "~/component/form/ReorderButtons"
import {
	ArtistSearchDialog,
	SongSearchDialog,
} from "~/component/form/SearchDialog"
import { palette } from "~/style/color/palette.stylex"
import { formStyles } from "~/style/primitives"
import { px } from "~/style/tokens.stylex"

import { removeTrack } from "../model"
import type { ReleaseTracksModel } from "../model"
import { entityInfoStyles } from "./entityInfo.stylex"
import type { ReleaseFormStore } from "./types"

const styles = stylex.create({
	trackFields: {
		display: "grid",
		gridTemplateColumns: {
			default: "repeat(2,minmax(0,1fr))",
			"@container (min-width: 28rem)": "repeat(2,minmax(0,1fr)) auto",
		},
		gap: px[8],
	},
	trackActions: {
		gridColumn: { default: "1 / -1", "@container (min-width: 28rem)": "auto" },
		display: "flex",
		alignItems: "center",
		justifyContent: "flex-end",
		gap: px[8],
	},
	trackNumber: {
		appearance: "textfield",
		"::-webkit-outer-spin-button": { WebkitAppearance: "none", margin: 0 },
		"::-webkit-inner-spin-button": { WebkitAppearance: "none", margin: 0 },
	},
	songPicker: {
		display: "grid",
		gridTemplateColumns: "1fr auto",
		alignItems: "center",
		gap: px[8],
		paddingLeft: px[4],
	},
	songName: { color: palette.slate[700] },
	placeholder: { color: palette.slate[400] },
	artists: {
		display: "flex",
		flexDirection: "column",
		gap: px[8],
		paddingLeft: px[4],
	},
	header: {
		display: "flex",
		alignItems: "center",
		justifyContent: "space-between",
		gap: px[8],
	},
	label: { margin: "0rem" },
	icon: { width: px[16], height: px[16], color: palette.slate[600] },
	list: { display: "flex", flexDirection: "column", gap: px[4] },
})

function TrackSongPicker(props: {
	song?: SongRef
	onSelect: (s: SongRef) => void
}) {
	const { t } = useLingui()
	return (
		<div {...stylex.attrs(styles.songPicker)}>
			<div {...stylex.attrs(styles.songName)}>
				<Show
					when={props.song}
					fallback={
						<span
							{...stylex.attrs(styles.placeholder)}
						>{t`No song selected`}</span>
					}
				>
					<span {...stylex.attrs(entityInfoStyles.name)}>
						{props.song?.title}
					</span>
				</Show>
			</div>
			<SongSearchDialog
				onSelect={props.onSelect}
				icon={<Pencil1Icon />}
			/>
		</div>
	)
}

function TrackArtistsField(props: {
	of: ReleaseFormStore
	trackIndex: number
	model: ReleaseTracksModel
}) {
	const { t } = useLingui()
	const artists = useFieldArray(
		() => props.of,
		() => ({ path: ["data", "tracks", props.trackIndex, "artists"] }),
	)
	const selected = useField(
		() => props.of,
		() => ({ path: artists.path }),
	)
	const canAddArtist = (artist: SimpleArtist) =>
		!props.model.hasArtist(selected, artist.id)
	const onAddArtist = (artist: SimpleArtist) =>
		props.model.addArtist(selected, artist)

	return (
		<div {...stylex.attrs(styles.artists)}>
			<div {...stylex.attrs(styles.header)}>
				<label
					{...stylex.attrs(formStyles.label, styles.label)}
				>{t`Track Artists`}</label>
				<ArtistSearchDialog
					onSelect={onAddArtist}
					filter={canAddArtist}
					icon={<PlusIcon {...stylex.attrs(styles.icon)} />}
				/>
			</div>

			<ul {...stylex.attrs(styles.list)}>
				<FormComp.ErrorList
					errors={artistListErrors(
						getDeepErrorEntries(props.of, { path: artists.path }),
					)}
				/>
				<For each={artists.items}>
					{(_, index) => {
						const creditName = useField(
							() => props.of,
							() => ({ path: [...artists.path, index(), "credit_name"] }),
						)
						const joinPhrase = useField(
							() => props.of,
							() => ({ path: [...artists.path, index(), "join_phrase"] }),
						)
						return (
							<ArtistCreditRow
								name={getInput(props.of, {
									path: [...artists.path, index(), "name"],
								})}
								creditName={creditName}
								joinPhrase={joinPhrase}
								index={index()}
								count={artists.items.length}
								onRemove={() => {
									const id = selected.input[index()]?.id
									if (id !== undefined) props.model.removeArtist(selected, id)
								}}
								onMove={(from, to) =>
									move(props.of, { path: artists.path, from, to })
								}
							/>
						)
					}}
				</For>
			</ul>
		</div>
	)
}

export function TrackItem(props: {
	index: number
	discTrackIndex: number
	discTrackCount: number
	onMove: (from: number, to: number) => void
	of: ReleaseFormStore
	model: ReleaseTracksModel
}) {
	const { t } = useLingui()
	const trackNumber = useField(
		() => props.of,
		() => ({
			path: ["data", "tracks", props.index, "track_number"],
		}),
	)

	const duration = useField(
		() => props.of,
		() => ({
			path: ["data", "tracks", props.index, "duration"],
		}),
	)

	const displayTitle = useField(
		() => props.of,
		() => ({
			path: ["data", "tracks", props.index, "display_title"],
		}),
	)

	const song = useField(
		() => props.of,
		() => ({
			path: ["data", "tracks", props.index, "song"],
		}),
	)

	const onRemoveTrack = () => removeTrack(props.of, props.index)

	return (
		<>
			<div {...stylex.attrs(styles.trackFields)}>
				<InputField.Root>
					<InputField.Input
						{...trackNumber.props}
						placeholder={t`Track number`}
						value={trackNumber.input ?? undefined}
					/>
					<InputField.Error>{trackNumber.errors?.[0]}</InputField.Error>
				</InputField.Root>
				<InputField.Root>
					<InputField.Input
						{...duration.props}
						styles={styles.trackNumber}
						type="number"
						placeholder={t`Duration (ms)`}
						value={duration.input ?? undefined}
					/>
					<InputField.Error>{duration.errors?.[0]}</InputField.Error>
				</InputField.Root>
				<div {...stylex.attrs(styles.trackActions)}>
					<Button
						onClick={onRemoveTrack}
						appearance="ghost"
						tone="gray"
						size="sm"
					>
						<Button.Icon>
							<Cross1Icon />
						</Button.Icon>
					</Button>
					<ReorderButtons
						index={props.discTrackIndex}
						count={props.discTrackCount}
						onMove={props.onMove}
					/>
				</div>
			</div>
			<InputField.Root>
				<InputField.Input
					{...displayTitle.props}
					placeholder={t`Display title`}
					value={displayTitle.input ?? undefined}
				/>
				<InputField.Error>{displayTitle.errors?.[0]}</InputField.Error>
			</InputField.Root>
			<TrackSongPicker
				song={song.input}
				onSelect={song.onInput}
			/>
			<For each={song.errors}>
				{(error) => <FormComp.ErrorMessage>{error}</FormComp.ErrorMessage>}
			</For>
			<TrackArtistsField
				of={props.of}
				trackIndex={props.index}
				model={props.model}
			/>
		</>
	)
}
