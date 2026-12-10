import { Field, Form, createForm } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { Link, Navigate, useNavigate } from "@tanstack/solid-router"
import { AuthApi } from "@thc/api"
import { Either } from "effect"
import { createSignal, onMount, onCleanup, Show } from "solid-js"

import { Button } from "~/component/atomic/button"
import { FormComp } from "~/component/atomic/form"
import { VerifyEmail as FormSchema } from "~/domain/auth/schema"
import { useCurrentUser } from "~/state/user"
import { link } from "~/style/link"
import { colors, lineHeights, fontSizes } from "~/style/tokens.stylex"

import { AuthPage } from "../component/AuthPage"
import { VerificationCodeField } from "../component/VerificationCodeField"
import { authStyles } from "../styles"
import { getVerificationSession, setVerificationSession } from "./session"
import type { VerificationSession } from "./session"

const styles = stylex.create({
	submitInfo: {
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: colors.textSecondary,
	},
	signinPrompt: {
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

function VerifyEmailForm(props: { session: VerificationSession }) {
	const { t } = useLingui()
	const nav = useNavigate()
	const userCtx = useCurrentUser()
	const form = createForm({ schema: FormSchema })
	const [submitError, setSubmitError] = createSignal<string>()
	const [submitInfo, setSubmitInfo] = createSignal<string>()
	const [now, setNow] = createSignal(Date.now())
	onMount(() => {
		const timer = globalThis.setInterval(() => setNow(Date.now()), 1000)
		onCleanup(() => globalThis.clearInterval(timer))
	})
	const resendCooldownSeconds = () =>
		Math.max(0, Math.ceil((props.session.resendAvailableAt - now()) / 1000))
	const handleSubmit = async (values: FormSchema) => {
		const email = props.session.email
		await userCtx.run(async () => {
			const result = await AuthApi.verifyEmail({
				body: { email, code: values.code },
			})
			if (Either.isLeft(result)) {
				setSubmitError(result.left.error)
				throw result.left
			}
		})
		setVerificationSession(undefined)
		await nav({ to: "/" })
	}
	const handleResend = async () => {
		if (
			props.session.requestStatus === "resending"
			|| props.session.resendAvailableAt > Date.now()
		)
			return
		setSubmitError(undefined)
		setSubmitInfo(undefined)
		const pending: VerificationSession = {
			...props.session,
			requestStatus: "resending",
		}
		setVerificationSession(pending)
		try {
			const result = await AuthApi.resendVerificationEmail({
				body: { email: pending.email },
			})
			if (getVerificationSession() !== pending) return
			if (Either.isLeft(result)) {
				setSubmitError(result.left.error)
				return
			}
			const receivedAt = Date.now()
			setNow(receivedAt)
			setVerificationSession({
				requestStatus: "idle",
				email: pending.email,
				resendAvailableAt:
					receivedAt + result.right.resend_cooldown_seconds * 1000,
			})
			setSubmitInfo(t`If eligible, a verification code has been sent`)
		} finally {
			if (getVerificationSession() === pending)
				setVerificationSession({ ...pending, requestStatus: "idle" })
		}
	}
	return (
		<AuthPage
			title={t`Verify email`}
			description={t`Enter the 6-digit code sent to ${props.session.email}, or click Resend if you haven't received it`}
		>
			<Form
				of={form}
				onSubmit={handleSubmit}
				{...stylex.attrs(authStyles.form)}
			>
				<div {...stylex.attrs(authStyles.formContent)}>
					<Field
						of={form}
						path={["code"]}
					>
						{(field) => <VerificationCodeField field={field} />}
					</Field>
					<FormComp.ErrorMessage styles={authStyles.formError}>
						{submitError()}
					</FormComp.ErrorMessage>
					<Show when={submitInfo()}>
						<div {...stylex.attrs(styles.submitInfo)}>{submitInfo()}</div>
					</Show>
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
						{t`Verify Email`}
					</Button>
					<Button
						type="button"
						onClick={() => {
							void handleResend()
						}}
						disabled={
							form.isSubmitting
							|| props.session.requestStatus === "resending"
							|| resendCooldownSeconds() > 0
						}
						appearance="soft"
						tone="gray"
						size="sm"
					>
						{resendCooldownSeconds() > 0
							? t`Resend (${resendCooldownSeconds()}s)`
							: t`Resend`}
					</Button>
				</div>
			</Form>
			<div {...stylex.attrs(styles.signinPrompt)}>
				{t`Already have an account?`}{" "}
				<Link
					to="/auth/sign-in"
					class={
						stylex.attrs(link.base, link.withUnderline, styles.signinLink).class
					}
				>
					{t`Sign in`}
				</Link>
			</div>
		</AuthPage>
	)
}

export function VerifyEmailPage() {
	return (
		<Show
			when={getVerificationSession()}
			fallback={
				<Navigate
					to="/auth/sign-up"
					replace
				/>
			}
		>
			{(session) => <VerifyEmailForm session={session()} />}
		</Show>
	)
}
