import {
	getDeepErrors,
	useFieldArray,
	getInput,
	useField,
	insert,
	move,
	remove,
} from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { StyleXStyles } from "@stylexjs/stylex"
import type { SimpleEvent } from "@thc/api"
import { Cross1Icon, Pencil1Icon, PlusIcon } from "@thc/icons/radix"
import { For } from "solid-js"

import { Button } from "~/component/atomic/button"
import { FormComp } from "~/component/atomic/form"
import { FieldArrayFallback } from "~/component/form"
import { ReferenceValue } from "~/component/form/ReferenceValue"
import { ReorderButtons } from "~/component/form/ReorderButtons"
import { EventSearchDialog } from "~/component/form/SearchDialog"
import { palette } from "~/style/color/palette.stylex"
import { formStyles } from "~/style/primitives"
import { px } from "~/style/tokens.stylex"

import { entityInfoStyles } from "./entityInfo.stylex"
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

const rowStyles = stylex.create({
	item: {
		display: "grid",
		height: "fit-content",
		gridTemplateColumns: "minmax(0,1fr) auto auto",
		alignItems: "center",
		overflowWrap: "anywhere",
		gap: px[8],
	},
})

function EventRow(props: {
	of: ReleaseFormStore
	index: number
	count: number
	isAvailable: (event: SimpleEvent) => boolean
}) {
	const { t } = useLingui()
	const field = useField(
		() => props.of,
		() => ({
			path: ["data", "release_events", props.index],
		}),
	)

	const searchEvent = () => (
		<EventSearchDialog
			filter={props.isAvailable}
			onSelect={field.onInput}
			icon={<Pencil1Icon {...stylex.attrs(styles.icon)} />}
		/>
	)

	const removeEvent = () =>
		remove(props.of, { path: ["data", "release_events"], at: props.index })

	return (
		<li {...stylex.attrs(rowStyles.item)}>
			<ReferenceValue
				group="events"
				value={field.input}
				empty={searchEvent()}
				invalidAction={searchEvent()}
			>
				{(value) => (
					<span {...stylex.attrs(entityInfoStyles.name)}>{value().name}</span>
				)}
			</ReferenceValue>
			<Button
				aria-label={t`Remove event`}
				onClick={removeEvent}
				appearance="ghost"
				tone="gray"
				size="sm"
			>
				<Button.Icon>
					<Cross1Icon />
				</Button.Icon>
			</Button>
			<ReorderButtons
				index={props.index}
				count={props.count}
				onMove={(from, to) =>
					move(props.of, { path: ["data", "release_events"], from, to })
				}
			/>
		</li>
	)
}

export function ReleaseEventsField(props: {
	of: ReleaseFormStore
	styles?: StyleXStyles
}) {
	const { t } = useLingui()

	const events = useFieldArray(() => props.of, {
		path: ["data", "release_events"],
	})

	const isAvailable = (value: SimpleEvent) =>
		!getInput(props.of, { path: events.path }).some(
			(reference) => reference.id === value.id,
		)

	const addEvent = (value: SimpleEvent) => {
		if (!isAvailable(value)) return

		insert(props.of, { path: events.path, initialInput: value })
	}

	return (
		<div {...stylex.attrs(styles.field, props.styles)}>
			<div {...stylex.attrs(styles.header)}>
				<label
					{...stylex.attrs(formStyles.label, styles.label)}
				>{t`Events`}</label>
				<div {...stylex.attrs(styles.actions)}>
					<EventSearchDialog
						onSelect={addEvent}
						filter={isAvailable}
						icon={<PlusIcon {...stylex.attrs(styles.icon)} />}
					/>
				</div>
			</div>
			<ul {...stylex.attrs(styles.list)}>
				<FormComp.ErrorList
					errors={getDeepErrors(props.of, { path: events.path })}
				/>
				<For
					each={events.items}
					fallback={<FieldArrayFallback />}
				>
					{(_, index) => (
						<EventRow
							of={props.of}
							index={index()}
							count={events.items.length}
							isAvailable={isAvailable}
						/>
					)}
				</For>
			</ul>
		</div>
	)
}
