import type { DeepErrorEntry } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { Cross1Icon } from "@thc/icons/radix"
import { createUniqueId, Show } from "solid-js"

import { inputStyles } from "~/component/atomic/Input"
import { Button } from "~/component/atomic/button"
import { FormComp } from "~/component/atomic/form"
import { fontSizes, px } from "~/style/tokens.stylex"

import { ReorderButtons } from "./ReorderButtons"
import type { FieldBinding } from "./types"

const styles = stylex.create({
	row: {
		display: "grid",
		gridTemplateColumns: "minmax(0,1fr)",
		gap: px[8],
	},
	header: {
		display: "flex",
		alignItems: "center",
		flexWrap: "wrap",
		gap: px[4],
	},
	name: { flexGrow: 1, overflowWrap: "anywhere" },
	controls: { display: "flex", alignItems: "center" },
	fields: {
		display: "flex",
		flexWrap: "wrap",
		alignItems: "center",
		gap: px[8],
	},
	input: { flex: "1 1 8rem", minWidth: 0 },
	custom: {
		display: "flex",
		alignItems: "center",
		gap: px[4],
		fontSize: fontSizes.sm,
	},
})

export function artistListErrors<T>(entries: DeepErrorEntry<T>[]) {
	return entries
		.filter(({ path }) => path.at(-1) !== "credit_name")
		.flatMap(({ errors }) => errors)
}

export function ArtistCreditRow(props: {
	name: string | undefined
	creditName: FieldBinding<string | null>
	joinPhrase: FieldBinding<string | null>
	index: number
	count: number
	onMove: (from: number, to: number) => void
	onRemove: () => void
}) {
	const { t } = useLingui()
	const errorId = createUniqueId()
	const creditNameError = () => props.creditName.errors?.[0]

	return (
		<li {...stylex.attrs(styles.row)}>
			<div {...stylex.attrs(styles.header)}>
				<span {...stylex.attrs(styles.name)}>{props.name}</span>
				<div {...stylex.attrs(styles.controls)}>
					<ReorderButtons
						index={props.index}
						count={props.count}
						onMove={props.onMove}
					/>
					<Button
						type="button"
						aria-label={t`Remove artist`}
						onClick={props.onRemove}
						appearance="ghost"
						tone="gray"
						size="sm"
					>
						<Button.Icon>
							<Cross1Icon />
						</Button.Icon>
					</Button>
				</div>
			</div>
			<div {...stylex.attrs(styles.fields)}>
				<input
					{...props.creditName.props}
					{...stylex.attrs(inputStyles.like, inputStyles.input, styles.input)}
					aria-label={t`Credit name`}
					aria-invalid={Boolean(creditNameError())}
					aria-describedby={creditNameError() ? errorId : undefined}
					placeholder={t`Credit name`}
					value={props.creditName.input ?? ""}
					onInput={(event) => {
						const value = event.currentTarget.value
						props.creditName.onInput(value === "" ? null : value)
					}}
				/>
				<label {...stylex.attrs(styles.custom)}>
					<input
						type="checkbox"
						checked={props.joinPhrase.input != null}
						onChange={(event) =>
							props.joinPhrase.onInput(event.currentTarget.checked ? "" : null)
						}
					/>
					{t`Custom join phrase`}
				</label>
				<Show when={props.joinPhrase.input != null}>
					<input
						{...props.joinPhrase.props}
						{...stylex.attrs(inputStyles.like, inputStyles.input, styles.input)}
						aria-label={t`Join phrase`}
						placeholder={t`No separator`}
						value={props.joinPhrase.input ?? ""}
					/>
				</Show>
			</div>
			<Show when={creditNameError()}>
				{(error) => (
					<FormComp.ErrorMessage id={errorId}>{error()}</FormComp.ErrorMessage>
				)}
			</Show>
		</li>
	)
}
