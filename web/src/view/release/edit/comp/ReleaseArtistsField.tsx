import {
	getDeepErrorEntries,
	useFieldArray,
	getInput,
	useField,
	move,
	insert,
	remove,
} from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { StyleXStyles } from "@stylexjs/stylex"
import type { SimpleArtist } from "@thc/api"
import { PlusIcon } from "@thc/icons/radix"
import { For, createMemo } from "solid-js"

import { FormComp } from "~/component/atomic/form"
import { FieldArrayFallback } from "~/component/form"
import {
	ArtistCreditRow,
	artistListErrors,
} from "~/component/form/ArtistCreditRow"
import { ArtistSearchDialog } from "~/component/form/SearchDialog"
import { palette } from "~/style/color/palette.stylex"
import { formStyles } from "~/style/primitives"
import { px } from "~/style/tokens.stylex"

import type { ReleaseFormStore } from "./types"

const styles = stylex.create({
	field: {
		display: "flex",
		minHeight: px[128],
		flexDirection: "column",
	},
	header: {
		marginBottom: px[16],
		display: "flex",
		placeContent: "space-between",
		alignItems: "center",
		gap: px[16],
	},
	label: { margin: "0rem" },
	actions: { display: "flex", gap: px[8] },
	icon: { width: px[16], height: px[16], color: palette.slate[600] },
	list: {
		display: "flex",
		height: "100%",
		flexDirection: "column",
		gap: px[8],
	},
})

export function ReleaseArtistsField(props: {
	of: ReleaseFormStore
	styles?: StyleXStyles
}) {
	const { t } = useLingui()

	const artists = useFieldArray(() => props.of, { path: ["data", "artists"] })

	const selected = createMemo(() => getInput(props.of, { path: artists.path }))

	const isAvailableArtist = (value: SimpleArtist) =>
		!selected().some((reference) => reference.id === value.id)

	const addArtist = (value: SimpleArtist) => {
		if (!isAvailableArtist(value)) return

		insert(props.of, { path: artists.path, initialInput: value })
	}

	return (
		<div {...stylex.attrs(styles.field, props.styles)}>
			<div {...stylex.attrs(styles.header)}>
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
			<ul {...stylex.attrs(styles.list)}>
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
