import { Field, Form, createForm } from "@formisch/solid"
import { plural } from "@lingui/core/macro"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { Navigate, useNavigate } from "@tanstack/solid-router"
import { onCleanup, onMount, Show } from "solid-js"
import type * as v from "valibot"

import { Button } from "~/component/atomic/button"
import { FormComp } from "~/component/atomic/form"
import { ResetPassword as ResetPasswordSchema } from "~/domain/auth/schema"

import { AuthPage } from "../component/AuthPage"
import { PasswordField } from "../component/PasswordField"
import { authStyles } from "../styles"
import { requestResetPassword } from "./request"
import { resetPasswordByKey } from "./reset_password_by_key"
import type { ResetPasswordSession } from "./session"
import {
	clearResetPasswordSession,
	clearResetPasswordSuccess,
	getResetPasswordSession,
	markResetPasswordSessionInvalid,
	markResetPasswordSuccess,
} from "./session"
import { createResetPasswordUiStore } from "./store"

type ResetPasswordValues = v.InferOutput<typeof ResetPasswordSchema>

function InvalidResetPasswordSession() {
	onMount(markResetPasswordSessionInvalid)

	return <Navigate to="/auth/forgot-password" />
}

function ResetPasswordForm(props: { resetSession: ResetPasswordSession }) {
	const { t } = useLingui()
	const nav = useNavigate()
	const uiStore = createResetPasswordUiStore()
	let expiryTimer: ReturnType<typeof globalThis.setTimeout> | undefined
	const form = createForm({ schema: ResetPasswordSchema })

	const clearExpiryTimer = () => {
		if (expiryTimer === undefined) return
		globalThis.clearTimeout(expiryTimer)
		expiryTimer = undefined
	}

	const redirectToForgotPassword = async () => {
		clearExpiryTimer()
		clearResetPasswordSession()
		clearResetPasswordSuccess()
		markResetPasswordSessionInvalid()
		await nav({ to: "/auth/forgot-password" })
	}

	onCleanup(clearExpiryTimer)

	onMount(() => {
		const remainingMs = props.resetSession.expiresAtMs - Date.now()

		if (remainingMs <= 0) {
			void redirectToForgotPassword()
			return
		}

		expiryTimer = globalThis.setTimeout(() => {
			void redirectToForgotPassword()
		}, remainingMs)
	})

	const handleSubmit = async (values: ResetPasswordValues) => {
		await resetPasswordByKey({
			password: values.password,
			onInvalidResetKey: redirectToForgotPassword,
			resetPasswordByKey: requestResetPassword,
			requestFailedMessage: t`Request failed`,
			invalidOrExpiredResetKeyMessage: t`Invalid or expired reset key`,
			onSuccess: async () => {
				clearExpiryTimer()
				markResetPasswordSuccess()
				await nav({ to: "/auth/reset-password/success" })
			},
			uiStore,
		})
	}

	return (
		<AuthPage
			title={t`Set a new password`}
			description={t({
				message: plural(props.resetSession.keyExpiresMinutes, {
					one: "This password reset is valid for # minute",
					other: "This password reset is valid for # minutes",
				}),
			})}
		>
			<Form
				of={form}
				onSubmit={handleSubmit}
				{...stylex.attrs(authStyles.form)}
			>
				<div {...stylex.attrs(authStyles.formContent)}>
					<div {...stylex.attrs(authStyles.fields)}>
						<Field
							of={form}
							path={["password"]}
						>
							{(field) => (
								<PasswordField
									label={t`New password`}
									field={field}
									showRequirementHint
								/>
							)}
						</Field>
						<Field
							of={form}
							path={["repeated_password"]}
						>
							{(field) => (
								<PasswordField
									label={t`Repeat new password`}
									field={field}
								/>
							)}
						</Field>
					</div>
					<FormComp.ErrorMessage styles={authStyles.formError}>
						{uiStore.state.resetPasswordError}
					</FormComp.ErrorMessage>
				</div>

				<div {...stylex.attrs(authStyles.actions)}>
					<Button
						type="submit"
						disabled={form.isSubmitting}
						appearance="solid"
						tone="reimu"
						size="sm"
						styles={authStyles.submitButton}
					>
						{t`Reset password`}
					</Button>
				</div>
			</Form>
		</AuthPage>
	)
}

export function ResetPasswordPage() {
	return (
		<Show
			keyed
			when={getResetPasswordSession()}
			fallback={<InvalidResetPasswordSession />}
		>
			{(resetSession) => <ResetPasswordForm resetSession={resetSession} />}
		</Show>
	)
}
