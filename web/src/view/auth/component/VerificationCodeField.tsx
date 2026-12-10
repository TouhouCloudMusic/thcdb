import type { FieldElementProps } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { StyleXStyles } from "@stylexjs/stylex"
import type { JSX } from "solid-js"
import { createSignal } from "solid-js"

import { InputField } from "~/component/atomic/form/Input"
import { px } from "~/style/tokens.stylex"

import { authStyles } from "../styles"
import { FieldLayout } from "./FieldLayout"

const styles = stylex.create({
	controls: { display: "flex", alignItems: "center", gap: px[8] },
	input: { minWidth: 0 },
})

type VerificationCodeFieldStore = {
	errors: [string, ...string[]] | null
	input: string | undefined
	props: FieldElementProps
}

type VerificationCodeFieldProps = {
	field: VerificationCodeFieldStore
	action?: JSX.Element
	styles?: StyleXStyles
	onInput?: JSX.EventHandler<HTMLInputElement, InputEvent>
}

export function VerificationCodeField(props: VerificationCodeFieldProps) {
	const { t } = useLingui()
	const [isEditing, setIsEditing] = createSignal(false)

	return (
		<FieldLayout
			label={t`Verification code`}
			error={isEditing() ? undefined : props.field.errors?.[0]}
			styles={props.styles}
		>
			<div {...stylex.attrs(styles.controls)}>
				<InputField.Input
					{...props.field.props}
					styles={[authStyles.input, styles.input]}
					type="text"
					inputMode="numeric"
					autocomplete="one-time-code"
					pattern="\\d*"
					maxLength={6}
					id="code"
					value={props.field.input ?? ""}
					onFocus={() => {
						setIsEditing(true)
						props.field.props.onFocus()
					}}
					onInput={(e) => {
						setIsEditing(true)
						const el = e.currentTarget
						const next = el.value.replaceAll(/\D/gu, "").slice(0, 6)
						if (el.value !== next) el.value = next
						props.field.props.onInput(e)
						props.onInput?.(e)
					}}
					onBlur={() => {
						setIsEditing(false)
						props.field.props.onBlur()
					}}
				/>
				{props.action}
			</div>
		</FieldLayout>
	)
}
