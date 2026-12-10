import { Field, Form, createForm } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { Link, useNavigate } from "@tanstack/solid-router"
import { AuthApi } from "@thc/api"
import { Either } from "effect"
import { createSignal } from "solid-js"

import { Button } from "~/component/atomic/button"
import { FormComp } from "~/component/atomic/form"
import { SignUp as FormSchema } from "~/domain/auth/schema"
import { link } from "~/style/link"
import { colors, lineHeights, fontSizes } from "~/style/tokens.stylex"

import { AuthPage } from "./component/AuthPage"
import { EmailField } from "./component/EmailField"
import { PasswordField } from "./component/PasswordField"
import { UsernameField } from "./component/UsernameField"
import { authStyles } from "./styles"
import { setVerificationSession } from "./verify_email/session"

const styles = stylex.create({
	signinPrompt: {
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: colors.textSecondary,
	},
	signinLink: { textDecorationLine: "underline" },
})

export function SignUpPage() {
	const { t } = useLingui()
	const nav = useNavigate()
	const form = createForm({ schema: FormSchema })
	const [submitError, setSubmitError] = createSignal<string>()
	const handleSubmit = async (values: FormSchema) => {
		const result = await AuthApi.signup({
			body: {
				username: values.username,
				email: values.email,
				password: values.password,
			},
		})
		if (Either.isLeft(result)) {
			setSubmitError(result.left.error)
			return
		}
		setVerificationSession({
			requestStatus: "idle",
			email: values.email.trim(),
			resendAvailableAt:
				Date.now() + result.right.resend_cooldown_seconds * 1000,
		})
		await nav({ to: "/auth/verify-email" })
	}

	return (
		<AuthPage title={t`Create account`}>
			<Form
				of={form}
				onSubmit={handleSubmit}
				{...stylex.attrs(authStyles.form)}
			>
				<div {...stylex.attrs(authStyles.formContent)}>
					<div {...stylex.attrs(authStyles.fields)}>
						<Field
							of={form}
							path={["username"]}
						>
							{(field) => <UsernameField field={field} />}
						</Field>
						<Field
							of={form}
							path={["email"]}
						>
							{(field) => <EmailField field={field} />}
						</Field>
						<Field
							of={form}
							path={["password"]}
						>
							{(field) => (
								<PasswordField
									label={t`Password`}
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
									label={t`Repeat password`}
									field={field}
								/>
							)}
						</Field>
					</div>
					<FormComp.ErrorMessage styles={authStyles.formError}>
						{submitError()}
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
						{t`Sign Up`}
					</Button>
				</div>
			</Form>
			<p {...stylex.attrs(styles.signinPrompt)}>
				{t`Already have an account?`}{" "}
				<Link
					to="/auth/sign-in"
					class={
						stylex.attrs(link.base, link.withUnderline, styles.signinLink).class
					}
				>{t`Sign in`}</Link>
			</p>
		</AuthPage>
	)
}
