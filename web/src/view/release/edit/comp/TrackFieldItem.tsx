import {
	getDeepErrorEntries,
	getInput,
	setInput,
	move,
	useField,
	useFieldArray,
} from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { SongRef } from "@thc/api"
import { Cross1Icon, Pencil1Icon } from "@thc/icons/radix"
import { createMemo, createUniqueId, For, Match, Show, Switch } from "solid-js"

import { Button } from "~/component/atomic/button"
import { FormComp } from "~/component/atomic/form"
import { InputField } from "~/component/atomic/form/Input"
import { ArtistCreditList } from "~/component/form/ArtistCreditList"
import { InvalidReferenceLabel } from "~/component/form/InvalidReferenceLabel"
import { ReorderButtons } from "~/component/form/ReorderButtons"
import { SongSearchDialog } from "~/component/form/SearchDialog"
import { useValidReference } from "~/component/form/reference"
import type { Reference } from "~/domain/shared/reference"
import { palette } from "~/style/color/palette.stylex"
import { px, fontSizes } from "~/style/tokens.stylex"
import { CreditReferenceName } from "~/view/entity/CreditReferenceName"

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
	warning: { fontSize: fontSizes.sm, overflowWrap: "anywhere" },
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
})

function TrackSongPicker(props: {
	song: Reference<SongRef> | undefined
	validSong: SongRef | undefined
	hasError: boolean
	onSelect: (s: SongRef) => void
}) {
	const { t } = useLingui()
	return (
		<div {...stylex.attrs(styles.songPicker)}>
			<div {...stylex.attrs(styles.songName)}>
				<Switch
					fallback={
						<span
							{...stylex.attrs(styles.placeholder)}
						>{t`No song selected`}</span>
					}
				>
					<Match when={props.validSong}>
						{(value) => (
							<span {...stylex.attrs(entityInfoStyles.name)}>
								{value().title}
							</span>
						)}
					</Match>
					<Match when={props.song}>
						{(reference) => (
							<InvalidReferenceLabel
								type="Song"
								id={reference().id}
							/>
						)}
					</Match>
					<Match when={props.hasError}>
						<FormComp.ErrorMessage role="alert">
							{t`Select a song for this track.`}
						</FormComp.ErrorMessage>
					</Match>
				</Switch>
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
	const artists = useFieldArray(
		() => props.of,
		() => ({ path: ["data", "tracks", props.trackIndex, "artists"] }),
	)
	const selected = useField(
		() => props.of,
		() => ({ path: artists.path }),
	)

	return (
		<ArtistCreditList
			variant="track"
			items={artists.items}
			selected={selected.input}
			errors={getDeepErrorEntries(props.of, { path: artists.path })}
			fieldAt={(index, key) =>
				useField(
					() => props.of,
					() => ({ path: [...artists.path, index(), key] }),
				)
			}
			onAdd={(artist) => props.model.addArtist(selected, artist)}
			onReplace={(index, input) =>
				setInput(props.of, { path: [...artists.path, index], input })
			}
			onMove={(from, to) => move(props.of, { path: artists.path, from, to })}
			onRemove={(index) => {
				const id = selected.input[index]?.id
				if (id !== undefined) props.model.removeArtist(selected, id)
			}}
		/>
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

	const validSong = useValidReference<SongRef>("songs", () => song.input)
	const warningId = createUniqueId()
	const affectedCredits = createMemo(() => {
		if (!song.input || validSong()) return []
		return getInput(props.of, { path: ["data", "credits"] }).filter((credit) =>
			credit.on?.includes(props.index),
		)
	})

	const onRemoveTrack = () => removeTrack(props.of, props.index)

	return (
		<>
			<Show when={affectedCredits().length > 0}>
				<ul
					id={warningId}
					{...stylex.attrs(styles.warning)}
				>
					<For each={affectedCredits()}>
						{(credit) => (
							<li>
								<CreditReferenceName
									group="artists"
									value={credit.artist}
									readOnly
								/>
								{" · "}
								<CreditReferenceName
									group="roles"
									value={credit.role}
									readOnly
								/>
								{" — "}
								{credit.on?.length === 1
									? t`Removing this track will delete this credit.`
									: t`If you remove this track, this credit will remain on the other selected tracks.`}
							</li>
						)}
					</For>
				</ul>
			</Show>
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
						aria-label={t`Remove track`}
						aria-describedby={
							affectedCredits().length > 0 ? warningId : undefined
						}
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
				validSong={validSong()}
				hasError={song.errors !== null}
				onSelect={song.onInput}
			/>
			<TrackArtistsField
				of={props.of}
				trackIndex={props.index}
				model={props.model}
			/>
		</>
	)
}
