import {
	getDeepErrorEntries,
	getInput,
	insert,
	move,
	remove,
	useField,
	useFieldArray,
} from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import type { StyleXStyles } from "@stylexjs/stylex"
import * as stylex from "@stylexjs/stylex"
import type { Artist, ArtistType } from "@thc/api"
import { Cross1Icon, PlusIcon } from "@thc/icons/radix"
import { Nil } from "@thc/toolkit/data"
import { createMemo } from "solid-js"
import type { JSX } from "solid-js"

import { Button } from "~/component/atomic/button"
import { FormComp } from "~/component/atomic/form"
import { Intersperse } from "~/component/data/Intersperse"
import { FieldArrayFallback } from "~/component/form"
import { ReorderButtons } from "~/component/form/ReorderButtons"
import { ArtistSearchDialog } from "~/component/form/SearchDialog"
import { palette } from "~/style/color/palette.stylex"
import { dividerStyles, formStyles } from "~/style/primitives"
import { px } from "~/style/tokens.stylex"

import { useArtistForm } from "../../context"
import type { ArtistSearchProps } from "../ArtistReferenceField"
import { ArtistReferenceField } from "../ArtistReferenceField"
import { MembershipRoleField } from "./role"
import { TenureFieldArray } from "./tenure"

const styles = stylex.create({
	field: {
		display: "grid",
		minHeight: px[128],
		width: px[384],
		maxWidth: "100%",
		gridTemplateColumns: "repeat(1, minmax(0, 1fr))",
	},
	fieldHeader: {
		marginBottom: px[8],
		display: "flex",
		alignItems: "center",
		justifyContent: "space-between",
	},
	label: {
		margin: 0,
	},
	actionIcon: {
		width: px[16],
		height: px[16],
		color: palette.slate[600],
	},
	entries: {
		display: "flex",
		height: "100%",
		flexDirection: "column",
	},
	firstDivider: {
		marginBottom: px[8],
	},
	entryDivider: {
		marginBlock: px[8],
	},
	lastDivider: {
		marginTop: px[8],
	},
})

const itemStyles = stylex.create({
	entry: {
		display: "flex",
		flexDirection: "column",
		gap: px[8],
	},
	entryHeader: {
		display: "grid",
		gridTemplateColumns: "minmax(0, 1fr) auto auto",
		alignItems: "center",
		overflowWrap: "anywhere",
	},
	removeButton: {
		padding: px[6],
	},
})

function MembershipRow(
	props: { membershipIndex: number; count: number } & ArtistSearchProps,
) {
	const { t } = useLingui()
	const { formStore } = useArtistForm()

	const artist = useField(formStore, () => ({
		path: ["data", "memberships", props.membershipIndex, "artist"],
	}))

	const removeMembership = () =>
		remove(formStore, {
			path: ["data", "memberships"],
			at: props.membershipIndex,
		})

	return (
		<li {...stylex.attrs(itemStyles.entry)}>
			<div {...stylex.attrs(itemStyles.entryHeader)}>
				<ArtistReferenceField
					field={artist}
					filter={props.filter}
					queryFilter={props.queryFilter}
					disabled={props.disabled}
				/>
				<ReorderButtons
					index={props.membershipIndex}
					count={props.count}
					onMove={(from, to) =>
						move(formStore, { path: ["data", "memberships"], from, to })
					}
				/>
				<Button
					aria-label={t`Remove`}
					onClick={removeMembership}
					appearance="ghost"
					tone="gray"
					size="sm"
					styles={itemStyles.removeButton}
				>
					<Button.Icon>
						<Cross1Icon />
					</Button.Icon>
				</Button>
			</div>
			<MembershipRoleField membershipIndex={props.membershipIndex} />
			<TenureFieldArray membershipIndex={props.membershipIndex} />
		</li>
	)
}

export function ArtistFormMembership(props: {
	styles?: StyleXStyles
}): JSX.Element {
	const { t } = useLingui()
	const context = useArtistForm()
	const { formStore, artistType } = context

	const memberships = useFieldArray(formStore, {
		path: ["data", "memberships"],
	})

	const artistErrors = () =>
		getDeepErrorEntries(formStore, { path: memberships.path })
			.filter(({ path }) => path.at(-1) === "artist")
			.flatMap(({ errors }) => errors)

	const targetArtistType = (): ArtistType | undefined => {
		if (artistType.input === "Solo") return "Multiple"
		if (artistType.input === "Multiple") return "Solo"
		return undefined
	}

	const selectedMemberships = () =>
		getInput(formStore, { path: memberships.path })

	const isAvailableArtist = (artist: Artist) =>
		artist.artist_type === targetArtistType()
		&& artist.id !== context.artistId
		&& !selectedMemberships().some(
			(membership) => membership.artist?.id === artist.id,
		)

	const artistSearchFilter = createMemo(() => {
		const exclusion = selectedMemberships().map(({ artist }) => artist!.id)

		if (context.artistId !== undefined) exclusion.push(context.artistId)

		return {
			artist_type: Nil.map((value) => [value], targetArtistType()),
			exclusion,
		}
	})

	const addMembership = (artist: Artist) => {
		if (!isAvailableArtist(artist)) return

		insert(formStore, {
			path: memberships.path,
			initialInput: { artist },
		})
	}

	return (
		<div {...stylex.attrs(styles.field, props.styles)}>
			<div {...stylex.attrs(styles.fieldHeader)}>
				<label
					{...stylex.attrs(formStyles.label, styles.label)}
				>{t`Membership`}</label>
				<ArtistSearchDialog
					onSelect={addMembership}
					disabled={targetArtistType() === undefined}
					queryFilter={artistSearchFilter()}
					filter={isAvailableArtist}
					icon={<PlusIcon {...stylex.attrs(styles.actionIcon)} />}
				/>
			</div>
			<ul {...stylex.attrs(styles.entries)}>
				<FormComp.ErrorList errors={artistErrors()} />
				<span
					{...stylex.attrs(dividerStyles.horizontal, styles.firstDivider)}
				></span>
				<Intersperse
					of={memberships.items}
					with={
						<span
							{...stylex.attrs(dividerStyles.horizontal, styles.entryDivider)}
						></span>
					}
					fallback={<FieldArrayFallback />}
				>
					{(_, index) => (
						<MembershipRow
							filter={isAvailableArtist}
							queryFilter={artistSearchFilter()}
							disabled={targetArtistType() === undefined}
							membershipIndex={index()}
							count={memberships.items.length}
						/>
					)}
				</Intersperse>
				<span
					{...stylex.attrs(dividerStyles.horizontal, styles.lastDivider)}
				></span>
			</ul>
		</div>
	)
}
