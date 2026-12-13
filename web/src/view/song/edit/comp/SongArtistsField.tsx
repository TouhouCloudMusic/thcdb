import {
	getDeepErrorEntries,
	getInput,
	useField,
	move,
	useFieldArray,
	insert,
	remove,
} from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { StyleXStyles } from "@stylexjs/stylex"
import type { SimpleArtist } from "@thc/api"
import { PlusIcon } from "@thc/icons/radix"
import { For } from "solid-js"

import { FormComp } from "~/component/atomic/form"
import { FieldArrayFallback } from "~/component/form"
import {
	ArtistCreditRow,
	artistListErrors,
} from "~/component/form/ArtistCreditRow"
import { ArtistSearchDialog } from "~/component/form/SearchDialog"
import { formStyles } from "~/style/primitives"
import { px } from "~/style/tokens.stylex"

import type { SongFormStore } from "./types"

const styles = stylex.create({
	field: {
		display: "flex",
		minHeight: px[128],
		flexDirection: "column",
	},
	fieldHeader: {
		marginBottom: px[16],
		display: "flex",
		placeContent: "space-between",
		alignItems: "center",
		gap: px[16],
	},
	label: {
		margin: 0,
	},
	actions: {
		display: "flex",
		gap: px[8],
	},
	icon: {
		width: px[16],
		height: px[16],
	},
	entries: {
		display: "flex",
		minHeight: px[128],
		flexDirection: "column",
		gap: px[8],
	},
})

export function SongArtistsField(props: {
	of: SongFormStore
	styles?: StyleXStyles
}) {
	const { t } = useLingui()

	const artists = useFieldArray(() => props.of, { path: ["data", "artists"] })

	const isAvailableArtist = (artist: SimpleArtist) =>
		!getInput(props.of, { path: artists.path }).some(
			(selected) => selected.id === artist.id,
		)

	const addArtist = (artist: SimpleArtist) => {
		if (!isAvailableArtist(artist)) return

		insert(props.of, { path: artists.path, initialInput: artist })
	}

	return (
		<div {...stylex.attrs(styles.field, props.styles)}>
			<div {...stylex.attrs(styles.fieldHeader)}>
				<label
					{...stylex.attrs(formStyles.label, styles.label)}
				>{t`Artists`}</label>
				<div {...stylex.attrs(styles.actions)}>
					<ArtistSearchDialog
						onSelect={addArtist}
						filter={isAvailableArtist}
						icon={<PlusIcon {...stylex.attrs(styles.icon)} />}
					/>
				</div>
			</div>
			<ul {...stylex.attrs(styles.entries)}>
				<FormComp.ErrorList
					errors={artistListErrors(
						getDeepErrorEntries(props.of, { path: artists.path }),
					)}
				/>
				<For
					each={artists.items}
					fallback={<FieldArrayFallback />}
				>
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
								onRemove={() =>
									remove(props.of, { path: artists.path, at: index() })
								}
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
