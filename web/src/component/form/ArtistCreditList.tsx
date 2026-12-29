import type { DeepErrorEntry, FieldArrayStore } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { SimpleArtist } from "@thc/api"
import { PlusIcon } from "@thc/icons/radix"
import { createMemo, For, Show, untrack } from "solid-js"
import type { Accessor } from "solid-js"

import { FormComp } from "~/component/atomic/form"
import type { ArtistCredit } from "~/domain/shared/artistCredit"
import { palette } from "~/style/color/palette.stylex"
import { formStyles } from "~/style/primitives"
import { px } from "~/style/tokens.stylex"

import { ArtistCreditRow } from "./ArtistCreditRow"
import type { ArtistCreditReference } from "./ArtistCreditRow"
import { FieldArrayFallback } from "./FieldArrayFallback"
import { ArtistSearchDialog } from "./SearchDialog"
import type { FieldBinding } from "./types"

const styles = stylex.create({
	field: { display: "flex", flexDirection: "column" },
	main: { minHeight: px[128] },
	track: { gap: px[8], paddingLeft: px[4] },
	header: {
		display: "flex",
		alignItems: "center",
		justifyContent: "space-between",
	},
	mainHeader: { marginBottom: px[16], gap: px[16] },
	trackHeader: { gap: px[8] },
	label: { margin: 0 },
	icon: { width: px[16], height: px[16] },
	muted: { color: palette.slate[600] },
	list: { display: "flex", flexDirection: "column", gap: px[8] },
	releaseList: { height: "100%" },
	trackList: { gap: px[4] },
})

type CreditFields = Pick<ArtistCredit, "credit_name" | "join_phrase">

export function ArtistCreditList<T>(props: {
	variant: "song" | "release" | "track"
	items: FieldArrayStore["items"]
	selected: ArtistCreditReference[]
	errors: DeepErrorEntry<T>[]
	fieldAt: (
		index: Accessor<number>,
		key: keyof CreditFields,
	) => FieldBinding<string | null>
	onAdd: (artist: SimpleArtist) => void
	onReplace: (index: number, artist: SimpleArtist & CreditFields) => void
	onMove: (from: number, to: number) => void
	onRemove: (index: number) => void
}) {
	const { t } = useLingui()
	const isTrack = () => props.variant === "track"
	const selected = createMemo(() => props.selected)
	const isAvailable = (artist: SimpleArtist) =>
		!selected().some((reference) => reference.id === artist.id)
	const addArtist = (artist: SimpleArtist) => {
		if (isAvailable(artist)) props.onAdd(artist)
	}
	const listErrors = () =>
		props.errors
			.filter(({ path }) => path.at(-1) !== "credit_name")
			.flatMap(({ errors }) => errors)

	return (
		<div
			{...stylex.attrs(styles.field, isTrack() ? styles.track : styles.main)}
		>
			<div
				{...stylex.attrs(
					styles.header,
					isTrack() ? styles.trackHeader : styles.mainHeader,
				)}
			>
				<label {...stylex.attrs(formStyles.label, styles.label)}>
					{isTrack() ? t`Track Artists` : t`Artists`}
				</label>
				<ArtistSearchDialog
					onSelect={addArtist}
					filter={isAvailable}
					icon={
						<PlusIcon
							{...stylex.attrs(
								styles.icon,
								props.variant !== "song" && styles.muted,
							)}
						/>
					}
				/>
			</div>
			<ul
				{...stylex.attrs(
					styles.list,
					props.variant === "song" && styles.main,
					props.variant === "release" && styles.releaseList,
					isTrack() && styles.trackList,
				)}
			>
				<FormComp.ErrorList errors={listErrors()} />
				<For
					each={props.items}
					fallback={!isTrack() && <FieldArrayFallback />}
				>
					{(_, index) => {
						const creditName = untrack(() =>
							props.fieldAt(index, "credit_name"),
						)
						const joinPhrase = untrack(() =>
							props.fieldAt(index, "join_phrase"),
						)
						const replaceArtist = (artist: SimpleArtist) => {
							if (!isAvailable(artist)) return
							props.onReplace(index(), {
								...artist,
								credit_name: creditName.input,
								join_phrase: joinPhrase.input,
							})
						}

						return (
							<Show when={selected()[index()]}>
								{(artist) => (
									<ArtistCreditRow
										artist={artist()}
										filter={isAvailable}
										onReplace={replaceArtist}
										creditName={creditName}
										joinPhrase={joinPhrase}
										index={index()}
										count={props.items.length}
										onMove={props.onMove}
										onRemove={() => props.onRemove(index())}
									/>
								)}
							</Show>
						)
					}}
				</For>
			</ul>
		</div>
	)
}
