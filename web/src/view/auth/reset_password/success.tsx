import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { Link, Navigate } from "@tanstack/solid-router"
import { onMount, Show } from "solid-js"

import { colors, lineHeights, fontSizes } from "~/style/tokens.stylex"

import { AuthPage } from "../component/AuthPage"
import { clearResetPasswordSession, hasResetPasswordSuccess } from "./session"

const styles = stylex.create({
	message: {
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: colors.textTertiary,
	},
	signinLink: {
		color: colors.textSecondary,
		textDecorationLine: "underline",
		textUnderlineOffset: "2px",
	},
})

function ResetPasswordSuccessContent() {
	const { t } = useLingui()

	onMount(clearResetPasswordSession)

	return (
		<AuthPage
			title={t`Password reset complete`}
			description={t`Your password has been updated successfully. You can now sign in with your new password`}
		>
			<div {...stylex.attrs(styles.message)}>
				{t`Back to`}{" "}
				<Link
					to="/auth/sign-in"
					{...stylex.attrs(styles.signinLink)}
				>
					{t`sign in`}
				</Link>
			</div>
		</AuthPage>
	)
}

export function ResetPasswordSuccessPage() {
	return (
		<Show
			when={hasResetPasswordSuccess()}
			fallback={<Navigate to="/auth/forgot-password" />}
		>
			<ResetPasswordSuccessContent />
		</Show>
	)
}
