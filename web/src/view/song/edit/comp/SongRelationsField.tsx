import { useFieldArray, insert, move, remove, useField } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { StyleXStyles } from "@stylexjs/stylex"
import type { Song, SongRelationDirection, SongRelationType } from "@thc/api"
import { Cross1Icon, Pencil1Icon, PlusIcon } from "@thc/icons/radix"
import { batch, createMemo, For, mapArray, Show } from "solid-js"

import { FormComp, Select } from "~/component/atomic"
import { inputStyles } from "~/component/atomic/Input"
import { Button } from "~/component/atomic/button"
import { FieldArrayFallback } from "~/component/form"
import { ReferenceValue } from "~/component/form/ReferenceValue"
import { ReorderButtons } from "~/component/form/ReorderButtons"
import { SongSearchDialog } from "~/component/form/SearchDialog"
import type { FieldBinding } from "~/component/form/types"
import type { Reference } from "~/domain/shared/reference"
import {
	SONG_RELATION_DIRECTIONS,
	SONG_RELATION_GROUP_LABELS,
	SONG_RELATION_TYPE_LABELS,
} from "~/domain/song/constants"
import type { SongRef } from "~/hey-api"
import { vSongRelationType } from "~/hey-api/valibot.gen"
import { textStyles } from "~/style"
import { dividerStyles, formStyles } from "~/style/primitives"
import { colors, px } from "~/style/tokens.stylex"

import type { SongFormStore } from "./types"

const fieldStyles = stylex.create({
	root: {
		containerType: "inline-size",
		display: "flex",
		flexDirection: "column",
	},
	header: {
		display: "flex",
		height: px[32],
		placeContent: "space-between",
		alignItems: "center",
		gap: px[16],
	},
	label: {
		marginBottom: 0,
	},
	group: { marginTop: px[16] },
	entries: {
		display: "flex",
		flexDirection: "column",
		marginTop: px[8],
		gap: px[8],
	},
	icon: {
		width: px[16],
		height: px[16],
	},
})

const rowStyles = stylex.create({
	root: {
		display: "grid",
		gridTemplateColumns: {
			default: "minmax(0,1fr)",
			"@container (28rem <= width < 56rem)": "repeat(2, minmax(0,1fr))",
			"@container (min-width: 56rem)":
				"minmax(0,1fr) 14rem 12rem minmax(0,1fr)",
		},
		gridTemplateAreas: {
			default: '"song" "direction" "type" "description"',
			"@container (28rem <= width < 56rem)":
				'"song song" "direction type" "description description"',
			"@container (min-width: 56rem)": '"song direction type description"',
		},
		gap: px[8],
	},
	selection: {
		gridArea: "song",
		display: "grid",
		gridTemplateColumns: "minmax(0,1fr) auto auto auto",
		alignItems: "center",
		columnGap: px[8],
	},
	value: {
		color: colors.textSecondary,
	},
	column: {
		display: "flex",
		flexDirection: "column",
	},
	directionColumn: { gridArea: "direction" },
	typeColumn: { gridArea: "type" },
	descriptionColumn: { gridArea: "description" },
	control: { display: "grid" },
	directionTrigger: {
		height: "auto",
		minHeight: px[32],
		paddingBlock: px[4],
	},
	directionValue: {
		whiteSpace: "normal",
		overflowWrap: "break-word",
	},
	removeButton: {
		padding: px[8],
	},
	errors: {
		gridColumn: "1 / -1",
		display: "grid",
		rowGap: px[8],
	},
	error: { marginTop: 0 },
	icon: {
		width: px[16],
		height: px[16],
	},
})

function SongRelationRow(props: {
	song: FieldBinding<Reference<SongRef>>
	direction: FieldBinding<SongRelationDirection>
	relationType: FieldBinding<SongRelationType>
	description: FieldBinding<string>
	selectSong: (song: Song) => void
	canSelectSong: (song: Song) => boolean
	removeRelation: () => void
	changeDirection: (direction: SongRelationDirection | undefined) => void
	index: number
	count: number
	onMove: (from: number, to: number) => void
	relationDirectionLabel: (direction: SongRelationDirection) => string
}) {
	const { t } = useLingui()
	return (
		<li {...stylex.attrs(rowStyles.root)}>
			<div {...stylex.attrs(rowStyles.selection)}>
				<ReferenceValue
					group="songs"
					value={props.song.input}
					empty={<div></div>}
				>
					{(value) => (
						<span {...stylex.attrs(textStyles.ellipsis, rowStyles.value)}>
							{value().title}
						</span>
					)}
				</ReferenceValue>
				<SongSearchDialog
					onSelect={props.selectSong}
					filter={props.canSelectSong}
					icon={<Pencil1Icon {...stylex.attrs(rowStyles.icon)} />}
				/>
				<ReorderButtons
					index={props.index}
					count={props.count}
					onMove={props.onMove}
				/>
				<Button
					aria-label={t`Remove`}
					onClick={props.removeRelation}
					appearance="ghost"
					tone="gray"
					styles={rowStyles.removeButton}
				>
					<Cross1Icon {...stylex.attrs(rowStyles.icon)} />
				</Button>
			</div>
			<div {...stylex.attrs(rowStyles.column, rowStyles.directionColumn)}>
				<Select.Root
					styles={rowStyles.control}
					fieldProps={props.direction.props}
					errors={props.direction.errors}
					value={props.direction.input}
					onChange={props.changeDirection}
					placeholder={t`-- Select direction --`}
					options={SONG_RELATION_DIRECTIONS}
					optionTextValue={props.relationDirectionLabel}
				>
					<Select.Trigger styles={rowStyles.directionTrigger}>
						<Select.Value styles={rowStyles.directionValue} />
						<Select.Icon />
					</Select.Trigger>
					<Select.Content />
					<Select.ErrorList />
				</Select.Root>
			</div>
			<div {...stylex.attrs(rowStyles.column, rowStyles.typeColumn)}>
				<Select.Root
					styles={rowStyles.control}
					fieldProps={props.relationType.props}
					errors={props.relationType.errors}
					value={props.relationType.input}
					onChange={props.relationType.onInput}
					placeholder={t`-- Select relation type --`}
					options={vSongRelationType.options}
					optionTextValue={(value) => t(SONG_RELATION_TYPE_LABELS[value])}
				>
					<Select.Trigger />
					<Select.Content />
					<Select.ErrorList />
				</Select.Root>
			</div>
			<div {...stylex.attrs(rowStyles.column, rowStyles.descriptionColumn)}>
				<input
					{...props.description.props}
					{...stylex.attrs(inputStyles.like, inputStyles.input)}
					placeholder={t`Description`}
					value={props.description.input ?? ""}
				/>
				<For each={props.description.errors}>
					{(error) => <FormComp.ErrorMessage>{error}</FormComp.ErrorMessage>}
				</For>
			</div>
			<Show when={props.song.errors}>
				<ul {...stylex.attrs(rowStyles.errors)}>
					<FormComp.ErrorList
						errors={props.song.errors}
						styles={rowStyles.error}
					/>
				</ul>
			</Show>
		</li>
	)
}

type Props = {
	of: SongFormStore
	styles?: StyleXStyles
	currentSongId?: number
}

export function SongRelationsField(props: Props) {
	const { t } = useLingui()

	const relations = useFieldArray(() => props.of, {
		path: ["data", "relations"],
	})

	const canSelectSong = (candidate: Song) =>
		candidate.id !== props.currentSongId

	const relationDirectionLabel = (value: SongRelationDirection) =>
		value === "Source"
			? t`Current song is the source`
			: t`Current song is the derived version`

	const rows = createMemo(
		mapArray(
			() => relations.items,
			(_, index) => {
				const song = useField(
					() => props.of,
					() => ({
						path: [...relations.path, index(), "song"],
					}),
				)

				const direction = useField(
					() => props.of,
					() => ({ path: [...relations.path, index(), "direction"] }),
				)
				const relationType = useField(
					() => props.of,
					() => ({
						path: [...relations.path, index(), "relation_type"],
					}),
				)

				const description = useField(
					() => props.of,
					() => ({
						path: [...relations.path, index(), "description"],
					}),
				)

				const selectSong = (selected: Song) => {
					if (!canSelectSong(selected)) return
					song.onInput(selected)
				}

				const changeDirection = (value: SongRelationDirection | undefined) => {
					if (!value || value === direction.input) return
					batch(() => {
						direction.onInput(value)
						move(props.of, {
							path: relations.path,
							from: index(),
							to: relations.items.length - 1,
						})
					})
				}

				const removeRelation = () =>
					remove(props.of, {
						path: relations.path,
						at: index(),
					})

				return {
					index,
					song,
					direction,
					relationType,
					description,
					selectSong,
					changeDirection,
					removeRelation,
				}
			},
		),
	)

	return (
		<div {...stylex.attrs(fieldStyles.root, props.styles)}>
			<label
				{...stylex.attrs(formStyles.label, fieldStyles.label)}
			>{t`Relations`}</label>
			<hr {...stylex.attrs(dividerStyles.horizontal)} />
			<FormComp.ErrorList errors={relations.errors} />
			<For each={SONG_RELATION_DIRECTIONS}>
				{(group) => {
					const label = () => t(SONG_RELATION_GROUP_LABELS[group])
					const groupRows = createMemo(() =>
						rows().filter((row) => row.direction.input === group),
					)
					const addRelation = (selected: Song) => {
						if (!canSelectSong(selected)) return
						insert(props.of, {
							path: relations.path,
							initialInput: {
								song: selected,
								direction: group,
								description: "",
							},
						})
					}
					const moveRelation = (from: number, to: number) => {
						const source = groupRows()[from]
						const target = groupRows()[to]
						if (source && target)
							move(props.of, {
								path: relations.path,
								from: source.index(),
								to: target.index(),
							})
					}

					return (
						<section
							aria-label={label()}
							{...stylex.attrs(fieldStyles.group)}
						>
							<div {...stylex.attrs(fieldStyles.header)}>
								<h3 {...stylex.attrs(formStyles.label, fieldStyles.label)}>
									{label()}
								</h3>
								<SongSearchDialog
									onSelect={addRelation}
									filter={canSelectSong}
									icon={<PlusIcon {...stylex.attrs(fieldStyles.icon)} />}
								/>
							</div>
							<ul {...stylex.attrs(fieldStyles.entries)}>
								<For
									each={groupRows()}
									fallback={<FieldArrayFallback />}
								>
									{(row, groupIndex) => (
										<SongRelationRow
											song={row.song}
											direction={row.direction}
											changeDirection={row.changeDirection}
											index={groupIndex()}
											count={groupRows().length}
											onMove={moveRelation}
											relationType={row.relationType}
											description={row.description}
											selectSong={row.selectSong}
											canSelectSong={canSelectSong}
											removeRelation={row.removeRelation}
											relationDirectionLabel={relationDirectionLabel}
										/>
									)}
								</For>
							</ul>
						</section>
					)
				}}
			</For>
		</div>
	)
}
