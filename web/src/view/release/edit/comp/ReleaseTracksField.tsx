import {
	useField,
	useFieldArray,
	getDeepErrorEntry,
	getErrors,
	getInput,
	insert,
} from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { StyleXStyles } from "@stylexjs/stylex"
import {
	PlusIcon,
	Pencil1Icon,
	ArrowLeftIcon,
	ArrowRightIcon,
} from "@thc/icons/radix"
import { For, Show, batch, createMemo, createSignal, untrack } from "solid-js"

import { Button } from "~/component/atomic/button"
import { FormComp } from "~/component/atomic/form"
import { InputField } from "~/component/atomic/form/Input"
import { Dialog } from "~/component/dialog"
import { ReorderButtons } from "~/component/form/ReorderButtons"
import {
	useInvalidReferenceCount,
	useReferenceInvalidity,
} from "~/component/form/reference"
import type { DiscInput } from "~/domain/release"
import { palette } from "~/style/color/palette.stylex"
import { formStyles } from "~/style/primitives"
import {
	radius,
	colors,
	lineHeights,
	fontSizes,
	px,
} from "~/style/tokens.stylex"

import { createReleaseTracksModel } from "../model"
import { TrackItem } from "./TrackFieldItem"
import type { ReleaseFormStore } from "./types"

const styles = stylex.create({
	inputSpacing: {
		marginBlockStart: 0,
		marginBlockEnd: { default: null, ":not(:last-child)": px[8] },
	},
	field: {
		containerType: "inline-size",
		display: "flex",
		flexDirection: "column",
	},
	list: {
		display: "flex",
		height: "100%",
		flexDirection: "column",
		gap: px[16],
	},
	emptyTrack: {
		display: "flex",
		height: px[128],
		alignItems: "center",
		justifyContent: "center",
		borderRadius: radius.sm,
		color: colors.textSecondary,
	},
	track: {
		display: "grid",
		gridTemplateColumns: "repeat(1, minmax(0, 1fr))",
		gap: px[8],
		borderRadius: radius.sm,
		borderWidth: "1px",
		borderStyle: "solid",
		borderColor: palette.slate[400],
		padding: px[12],
	},
	header: {
		marginBottom: px[16],
		display: "flex",
		flexDirection: "column",
		gap: px[8],
	},
	heading: {
		display: "flex",
		alignItems: "center",
		justifyContent: "space-between",
	},
	label: { margin: "0rem" },
	addTrackButton: { height: "max-content", padding: px[8] },
	icon: { width: px[16], height: px[16] },
	navigation: {
		display: "flex",
		alignItems: "center",
		justifyContent: "space-between",
		gap: px[8],
	},
	previousDiscButton: { height: "max-content", padding: px[8] },
	discActions: {
		display: "flex",
		alignItems: "center",
		justifyContent: "center",
		flexWrap: "wrap",
		gap: px[8],
	},
	discName: {
		overflowWrap: "anywhere",
		borderRadius: radius.sm,
		paddingInline: px[8],
		lineHeight: 1,
		color: colors.textPrimary,
	},
	defaultDiscName: { color: colors.textTertiary },
	addDiscButton: { padding: px[8] },
	nextDiscButton: { padding: px[8] },
	renameTrigger: { height: "100%", padding: px[8] },
	renameDialog: {
		width: "100%",
		maxWidth: px[384],
		borderRadius: radius.sm,
		padding: px[16],
	},
	renameTitle: { fontSize: fontSizes.lg, lineHeight: lineHeights.lg },
	renameInput: { marginTop: px[16] },
	renameActions: {
		marginTop: px[16],
		display: "flex",
		justifyContent: "flex-end",
		gap: px[8],
	},
})

export function ReleaseTracksField(props: {
	of: ReleaseFormStore
	styles?: StyleXStyles
}) {
	const { t } = useLingui()

	const discs = createMemo(() =>
		getInput(props.of, { path: ["data", "discs"] }),
	)

	const discCount = createMemo(() => discs().length)
	const [requestedDisc, setSelectedDisc] = createSignal(0)
	const selectedDisc = createMemo(() =>
		requestedDisc() < discCount() ? requestedDisc() : 0,
	)

	const model = untrack(() => createReleaseTracksModel(props.of))

	const tracks = useFieldArray(() => props.of, { path: ["data", "tracks"] })
	let trackList: HTMLUListElement | undefined

	const visibleTracks = createMemo(() =>
		tracks.items.filter(
			(_, index) =>
				getInput(props.of, { path: [...tracks.path, index, "disc_index"] })
				=== selectedDisc(),
		),
	)

	const isInvalid = useReferenceInvalidity()
	const invalidCount = useInvalidReferenceCount()
	const hiddenInvalidDisc = createMemo(() => {
		if (!invalidCount()) return
		const invalid = getInput(props.of, { path: tracks.path }).find(
			({ disc_index, song, artists }) =>
				disc_index !== selectedDisc()
				&& ((song && isInvalid("songs", song.id))
					|| artists.some(
						({ id }) => id !== undefined && isInvalid("artists", id),
					)),
		)
		return invalid?.disc_index
	})

	const hiddenErrorDisc = createMemo(() => {
		const error = getDeepErrorEntry(props.of, { path: tracks.path })
		const index = error?.path.at(2)
		if (typeof index !== "number") return

		const disc = getInput(props.of, {
			path: [...tracks.path, index, "disc_index"],
		})
		if (disc !== selectedDisc()) return disc
	})

	const revealTrackError = () => {
		setSelectedDisc(hiddenErrorDisc()!)
		trackList
			?.querySelector<HTMLElement>('[aria-invalid="true"], [data-form-error]')
			?.focus()
	}

	const onMoveDisc = (from: number, to: number) => {
		batch(() => {
			model.swapDiscs(from, to)
			setSelectedDisc(to)
		})
	}

	const onMoveTrack = (from: number, to: number) => {
		const visible = visibleTracks()
		model.swapTracks(
			tracks.items.indexOf(visible[from]!),
			tracks.items.indexOf(visible[to]!),
		)
	}

	const onAddDisc = () => {
		const nextIndex = discCount()

		const initial: DiscInput = { name: "" }
		insert(props.of, { path: ["data", "discs"], initialInput: initial })
		setSelectedDisc(nextIndex)
	}

	const onAddTrack = () => {
		if (discCount() === 0) onAddDisc()
		model.addTrack(selectedDisc())
	}

	const discRequirement = () => t`A release needs at least one disc.`

	const currentDiscName = createMemo(() => {
		const d = discs()[selectedDisc()]
		if (d?.name && d.name.length > 0) return d.name
		return `Disc ${selectedDisc() + 1}`
	})

	const isDefaultName = createMemo(() => {
		return !discs()[selectedDisc()]?.name
	})

	const onPrevDisc = () => {
		setSelectedDisc((selectedDisc() - 1 + discCount()) % discCount())
	}

	const onNextDisc = () => {
		setSelectedDisc((selectedDisc() + 1) % discCount())
	}

	return (
		<div {...stylex.attrs(styles.field, props.styles)}>
			<div {...stylex.attrs(styles.header)}>
				<div {...stylex.attrs(styles.heading)}>
					<label
						{...stylex.attrs(formStyles.label, styles.label)}
					>{t`Tracks`}</label>
					<Button
						appearance="ghost"
						tone="gray"
						styles={styles.addTrackButton}
						onClick={onAddTrack}
						title={t`Add track`}
					>
						<PlusIcon {...stylex.attrs(styles.icon)} />
					</Button>
				</div>
				<Show
					when={discCount() > 0}
					fallback={
						<div {...stylex.attrs(styles.discActions)}>
							<Show
								when={getErrors(props.of, { path: ["data", "discs"] })?.length}
								fallback={<span>{discRequirement()}</span>}
							>
								<FormComp.ErrorMessage role="alert">
									{discRequirement()}
								</FormComp.ErrorMessage>
							</Show>
							<Button
								type="button"
								appearance="outline"
								tone="gray"
								size="sm"
								onClick={onAddDisc}
							>{t`Add disc`}</Button>
						</div>
					}
				>
					<div {...stylex.attrs(styles.navigation)}>
						<Button
							appearance="ghost"
							tone="gray"
							styles={styles.previousDiscButton}
							onClick={onPrevDisc}
							title={t`Previous disc`}
						>
							<ArrowLeftIcon {...stylex.attrs(styles.icon)} />
						</Button>
						<div {...stylex.attrs(styles.discActions)}>
							<div
								{...stylex.attrs(
									styles.discName,
									isDefaultName() && styles.defaultDiscName,
								)}
							>
								{currentDiscName()} {isDefaultName() && "(default)"}
							</div>
							<EditDiscNameDialog
								of={props.of}
								index={selectedDisc()}
								currentName={currentDiscName}
							/>
							<Show when={discCount() > 1}>
								<ReorderButtons
									index={selectedDisc()}
									count={discCount()}
									onMove={onMoveDisc}
								/>
							</Show>
							<Button
								appearance="ghost"
								tone="gray"
								size="sm"
								styles={styles.addDiscButton}
								onClick={onAddDisc}
								title={t`Add disc`}
							>
								<Button.Icon>
									<PlusIcon {...stylex.attrs(styles.icon)} />
								</Button.Icon>
							</Button>
						</div>
						<Button
							appearance="ghost"
							tone="gray"
							styles={styles.nextDiscButton}
							onClick={onNextDisc}
							title={t`Next disc`}
						>
							<ArrowRightIcon {...stylex.attrs(styles.icon)} />
						</Button>
					</div>
				</Show>
				<Show when={hiddenInvalidDisc() !== undefined}>
					<Button
						type="button"
						data-reveal-invalid-reference
						appearance="ghost"
						tone="reimu"
						size="sm"
						onClick={() => setSelectedDisc(hiddenInvalidDisc()!)}
					>{t`Show invalid references on disc ${hiddenInvalidDisc()! + 1}`}</Button>
				</Show>
				<Show when={hiddenErrorDisc() !== undefined}>
					<Button
						type="button"
						data-reveal-error
						appearance="ghost"
						tone="reimu"
						size="sm"
						onClick={revealTrackError}
					>{t`Show track errors on disc ${hiddenErrorDisc()! + 1}`}</Button>
				</Show>
			</div>
			<ul
				ref={(element) => {
					trackList = element
				}}
				{...stylex.attrs(styles.list)}
			>
				<For
					each={visibleTracks()}
					fallback={
						<Show when={discCount() > 0}>
							<li
								{...stylex.attrs(styles.emptyTrack)}
							>{t`No tracks under this disc.`}</li>
						</Show>
					}
				>
					{(trackId, index) => (
						<li {...stylex.attrs(styles.track)}>
							<TrackItem
								index={tracks.items.indexOf(trackId)}
								discTrackIndex={index()}
								discTrackCount={visibleTracks().length}
								onMove={onMoveTrack}
								of={props.of}
								model={model}
							/>
						</li>
					)}
				</For>
			</ul>
		</div>
	)
}

type DiscNameDialogProps = {
	currentName: () => string
	of: ReleaseFormStore
	index: number
}

function EditDiscNameDialog(props: DiscNameDialogProps) {
	const { t } = useLingui()

	const field = useField(
		() => props.of,
		() => ({ path: ["data", "discs", props.index, "name"] }),
	)
	const [open, setOpen] = createSignal(false)

	const [name, setName] = createSignal("")

	const syncOpen = (state: boolean) => {
		setOpen(state)
		if (state) {
			const initial = props.currentName().trim()
			setName(initial)
		}
	}

	const confirm = () => {
		const next = name().trim()
		if (props.currentName() !== next) field.onInput(next)
		setOpen(false)
	}

	return (
		<Dialog.Root
			open={open()}
			onOpenChange={syncOpen}
		>
			<Dialog.Trigger
				as={Button}
				appearance="ghost"
				tone="gray"
				size="sm"
				styles={styles.renameTrigger}
				title={t`Rename disc`}
			>
				<Pencil1Icon {...stylex.attrs(styles.icon)} />
			</Dialog.Trigger>
			<Dialog.Portal>
				<Dialog.Overlay />
				<Dialog.Content styles={styles.renameDialog}>
					<Dialog.Title
						styles={styles.renameTitle}
					>{t`Rename Disc`}</Dialog.Title>
					<div {...stylex.attrs(styles.renameInput)}>
						<InputField.Root styles={styles.inputSpacing}>
							<InputField.Input
								placeholder={t`Disc name`}
								value={name()}
								onInput={(e) => {
									const value = e.currentTarget.value
									setName(value)
								}}
							/>
						</InputField.Root>
					</div>
					<div {...stylex.attrs(styles.renameActions)}>
						<Dialog.CloseButton
							as={Button}
							appearance="ghost"
							tone="gray"
						>
							{t`Cancel`}
						</Dialog.CloseButton>
						<Button
							appearance="solid"
							tone="reimu"
							onClick={confirm}
						>
							Confirm
						</Button>
					</div>
				</Dialog.Content>
			</Dialog.Portal>
		</Dialog.Root>
	)
}
