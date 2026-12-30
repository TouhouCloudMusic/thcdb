import { msg } from "@lingui/core/macro"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { StyleXStyles } from "@stylexjs/stylex"
import { createSignal, For, onMount, Show, untrack } from "solid-js"
import type { JSX } from "solid-js"

import { PageLayout } from "~/layout/PageLayout"
import { palette } from "~/style/color/palette.stylex"
import { colors, fontSizes, lineHeights, px } from "~/style/tokens.stylex"

import { DiffEntries } from "./DiffEntries"
import { datesLabel, RECORDING_PERIOD } from "./dateLabels"
import type { EntityDetailType } from "./entityMap"
import type { EditorEdit, MergeByEntity, OutdatedEdit } from "./model"

const styles = stylex.create({
	combined: {
		display: "grid",
		gridTemplateRows: "auto 1fr",
		gridTemplateColumns: "minmax(0, 1fr)",
	},
	body: {
		minWidth: 0,
		padding: { default: px[16], "@media (min-width: 48rem)": px[32] },
		color: colors.textSecondary,
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		overflowWrap: "anywhere",
	},
	step: {
		marginTop: px[16],
		marginBottom: px[8],
		color: colors.textPrimary,
		fontSize: fontSizes.lg,
		fontWeight: 500,
	},
	heading: {
		marginTop: px[24],
		paddingInline: px[16],
		paddingBlock: px[12],
		fontWeight: 500,
		color: colors.textPrimary,
		backgroundColor: colors.backgroundSecondary,
	},
	details: {
		cursor: "pointer",
		paddingBlock: px[12],
	},
	conflict: {
		marginTop: `-${px[24]}`,
		minWidth: 0,
		fontSize: fontSizes.sm,
		color: colors.textSecondary,
		overflowWrap: "anywhere",
	},
	resolution: {
		display: "flex",
		alignItems: "center",
		gap: px[8],
		minHeight: px[48],
		paddingInline: px[12],
		backgroundColor: palette.reimu[100],
		color: colors.textPrimary,
		fontSize: fontSizes.sm,
		cursor: "pointer",
	},
	resolved: {
		backgroundColor: colors.backgroundSecondary,
	},
	checkbox: {
		accentColor: palette.reimu[600],
	},
})

type MergeField<Entity extends EntityDetailType> =
	MergeByEntity[Entity]["conflicts"][number]["fields"][number]

const FIELD_LABELS = {
	name: msg`Name`,
	title: msg`Title`,
	artist_type: msg`Artist Type`,
	release_type: msg`Release Type`,
	type: msg`Tag Type`,
	aliases: msg`Aliases`,
	text_aliases: msg`Text Aliases`,
	alternative_names: msg`Alternative Names`,
	localized_names: msg`Localized Names`,
	localized_titles: msg`Localized Titles`,
	search_terms: msg`Search terms`,
	memberships: msg`Membership`,
	founders: msg`Founders`,
	start_location: msg`Start Location`,
	current_location: msg`Current Location`,
	location: msg`Location`,
	release_date: msg`Release date`,
	recording_period: RECORDING_PERIOD,
	short_description: msg`Short Description`,
	description: msg`Description`,
	artists: msg`Artists`,
	catalog_numbers: msg`Catalog Numbers`,
	release_events: msg`Events`,
	discs: msg`Discs`,
	tracks: msg`Tracks`,
	credits: msg`Credits`,
	languages: msg`Languages`,
	relations: msg`Relations`,
	links: msg`Links`,
} satisfies Record<
	Exclude<MergeField<EntityDetailType>, "dates">,
	ReturnType<typeof msg>
>

type MergeProps = {
	edit: OutdatedEdit
	hasLocalChanges: boolean
}

function MergedChanges(props: MergeProps) {
	const { t } = useLingui()
	return (
		<>
			<p
				tabindex="-1"
				ref={(element) => {
					onMount(() => {
						if (props.hasLocalChanges) element.focus()
					})
				}}
			>
				{props.hasLocalChanges
					? t`The published data changed while you were editing. Review how your draft merges with the latest version before submitting again.`
					: t`The published data has changed. Review the merged draft, then continue editing.`}
			</p>
			<Show when={props.edit.merge.conflicts.length > 0}>
				<h2 {...stylex.attrs(styles.step)}>{t`Resolve conflicts`}</h2>
				<p>{t`Check each box to confirm your answer, even if you leave an optional field empty. Then preview your changes or edit all fields.`}</p>
			</Show>
			<Show
				when={
					props.edit.changes.length > 0
					|| props.edit.merge.conflicts.length === 0
				}
			>
				<details open={props.edit.merge.conflicts.length === 0}>
					<summary
						{...stylex.attrs(styles.details)}
					>{t`Automatically merged changes`}</summary>
					<DiffEntries
						entityType={props.edit.merge.entity_type}
						changes={props.edit.changes}
					/>
				</details>
			</Show>
		</>
	)
}

function VersionComparison(props: {
	edit: OutdatedEdit
	fields?: readonly string[]
	names?: string
}) {
	const { t } = useLingui()
	const changes = (entries: OutdatedEdit["changes"]) => {
		const fields = props.fields?.map((field) =>
			props.edit.merge.entity_type === "Artist" && field === "text_aliases"
				? "text_alias"
				: field,
		)
		return fields
			? entries.filter(({ path }) =>
					fields.some(
						(field) => path === field || path.startsWith(`${field}.`),
					),
				)
			: entries
	}
	return (
		<details>
			<summary {...stylex.attrs(styles.details)}>
				{props.names
					? t`Compare changes to ${props.names}`
					: t`Compare both versions with the original`}
			</summary>
			<h2 {...stylex.attrs(styles.heading)}>{t`Proposed changes`}</h2>
			<DiffEntries
				entityType={props.edit.merge.entity_type}
				changes={changes(props.edit.proposed_changes)}
			/>
			<h2 {...stylex.attrs(styles.heading)}>{t`Published changes`}</h2>
			<DiffEntries
				entityType={props.edit.merge.entity_type}
				changes={changes(props.edit.upstream_changes)}
			/>
		</details>
	)
}

export function MergedEditor(props: MergeProps & { children: JSX.Element }) {
	return (
		<div {...stylex.attrs(styles.combined)}>
			<PageLayout styles={styles.body}>
				<MergedChanges
					edit={props.edit}
					hasLocalChanges={props.hasLocalChanges}
				/>
				<VersionComparison edit={props.edit} />
			</PageLayout>
			{props.children}
		</div>
	)
}

export function createConflictResolution<Entity extends EntityDetailType>(
	edit: Extract<EditorEdit, { kind: "Outdated" }> | undefined,
	hasInvalidReferences: () => boolean,
	revealErrors: () => boolean,
) {
	const conflicts =
		edit?.merge.conflicts.map(({ fields }) => {
			const [resolved, setResolved] = createSignal(false)
			return { fields, resolved, setResolved }
		}) ?? []

	const [editingAll, setEditingAll] = createSignal(
		untrack(hasInvalidReferences),
	)
	const resolving = () =>
		conflicts.length > 0 && !editingAll() && !revealErrors()
	const showField = (field: MergeField<Entity>) =>
		!resolving()
		|| conflicts.some((group) => group.fields.some((name) => name === field))

	type Props = {
		field: MergeField<Entity> | MergeField<Entity>[]
		children: JSX.Element
		disabled?: boolean
		styles?: StyleXStyles
	}

	function EditField(props: Props) {
		const { t } = useLingui()
		const groups = untrack(() => {
			const fields: MergeField<EntityDetailType>[] = Array.isArray(props.field)
				? props.field
				: [props.field]
			return conflicts.filter(
				(group) =>
					group.fields.length > 0
					&& group.fields.every((field) => fields.includes(field)),
			)
		})

		return (
			<Show when={!resolving() || groups.length > 0}>
				{props.children}
				<For each={groups}>
					{(conflict) => {
						const names = () =>
							conflict.fields
								.map((field) =>
									t(
										field === "dates"
											? datesLabel(edit?.merge.entity_type)
											: FIELD_LABELS[field],
									),
								)
								.join(", ")
						return (
							<div {...stylex.attrs(styles.conflict, props.styles)}>
								<Show when={edit}>
									{(revision) => (
										<VersionComparison
											edit={revision()}
											fields={conflict.fields}
											names={names()}
										/>
									)}
								</Show>
								<label
									{...stylex.attrs(
										styles.resolution,
										conflict.resolved() && styles.resolved,
									)}
								>
									<input
										{...stylex.attrs(styles.checkbox)}
										type="checkbox"
										name={`resolved-${conflict.fields.join("-")}`}
										disabled={props.disabled}
										checked={conflict.resolved()}
										onChange={(event) =>
											conflict.setResolved(event.currentTarget.checked)
										}
									/>
									{t`Mark as resolved: ${names()}`}
								</label>
							</div>
						)
					}}
				</For>
			</Show>
		)
	}

	return {
		EditField,
		showField,
		resolving,
		editAll: () => setEditingAll(true),
		reopen: (field: MergeField<Entity>) => {
			for (const conflict of conflicts) {
				if (conflict.fields.some((name) => name === field))
					conflict.setResolved(false)
			}
		},
		hasUnresolved: () => conflicts.some(({ resolved }) => !resolved()),
		hasResolutions: () => conflicts.some(({ resolved }) => resolved()),
		reset: () => {
			setEditingAll(hasInvalidReferences())
			for (const conflict of conflicts) conflict.setResolved(false)
		},
	}
}
