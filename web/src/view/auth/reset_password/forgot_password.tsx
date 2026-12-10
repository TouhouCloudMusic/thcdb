import {
	Field,
	Form,
	createForm,
	getInput,
	setErrors,
	setInput,
} from "@formisch/solid"
import { plural } from "@lingui/core/macro"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { Link, useNavigate } from "@tanstack/solid-router"
import { Match, onCleanup, onMount, Show, Switch, untrack } from "solid-js"
import type * as v from "valibot"
import {
	email as emailSchema,
	maxLength,
	minLength,
	pipe,
	regex,
	safeParse,
	string,
} from "valibot"

import { Button } from "~/component/atomic/button"
import { FormComp } from "~/component/atomic/form"
import { VerifyResetCode as VerifyResetCodeSchema } from "~/domain/auth/schema"
import { infoStyles } from "~/style/primitives"
import {
	colors,
	controlHeights,
	lineHeights,
	fontSizes,
	px,
} from "~/style/tokens.stylex"

import { AuthPage } from "../component/AuthPage"
import { EmailField } from "../component/EmailField"
import { VerificationCodeField } from "../component/VerificationCodeField"
import { authStyles } from "../styles"
import { requestForgotPassword, requestVerifyResetCode } from "./request"
import { sendResetCode } from "./send_reset_code"
import {
	clearResetPasswordSession,
	clearResetPasswordSessionWarning,
	clearResetPasswordSuccess,
	getResetPasswordEmail,
	hasResetPasswordSessionWarning,
	saveResetPasswordEmail,
	saveResetPasswordSession,
} from "./session"
import { createResetPasswordUiStore } from "./store"
import { verifyResetCode } from "./verify_reset_code"

const styles = stylex.create({
	recipientValue: {
		display: "grid",
		gridTemplateColumns: "minmax(0,1fr) auto",
		alignItems: "center",
		columnGap: px[8],
	},
	recipientAddress: { overflowWrap: "anywhere" },
	instructions: {
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: colors.textTertiary,
	},
	resend: { blockSize: controlHeights.sm, flexShrink: 0 },
	resendStatus: {
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: colors.textTertiary,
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

type VerifyResetCodeValues = v.InferOutput<typeof VerifyResetCodeSchema>
type ResetPasswordEmailSchemaMessages = {
	required: string
	invalid: string
}
type ResetPasswordCodeSchemaMessages = {
	length: string
	invalid: string
}

function createResetPasswordEmailSchema(
	messages: ResetPasswordEmailSchemaMessages,
) {
	return pipe(
		string(),
		minLength(1, messages.required),
		emailSchema(messages.invalid),
	)
}

function createResetPasswordCodeSchema(
	messages: ResetPasswordCodeSchemaMessages,
) {
	return pipe(
		string(),
		minLength(6, messages.length),
		maxLength(6, messages.length),
		regex(/^\d{6}$/u, messages.invalid),
	)
}

function getEmailErrors(
	input: string,
	messages: ResetPasswordEmailSchemaMessages,
): [string, ...string[]] | null {
	const result = safeParse(
		createResetPasswordEmailSchema(messages),
		input.trim(),
	)
	if (result.success) return null
	return [result.issues[0].message]
}

function getCodeErrors(
	input: string,
	messages: ResetPasswordCodeSchemaMessages,
): [string, ...string[]] | null {
	const result = safeParse(createResetPasswordCodeSchema(messages), input)
	if (result.success) return null
	return [result.issues[0].message]
}

function VerifyStepHeader(props: {
	email: string
	isSendingCode: boolean
	onChangeEmail: () => void
}) {
	const { t } = useLingui()

	return (
		<dl>
			<dt {...stylex.attrs(infoStyles.label)}>{t`Email`}</dt>
			<dd {...stylex.attrs(styles.recipientValue)}>
				<span {...stylex.attrs(infoStyles.detail, styles.recipientAddress)}>
					{props.email}
				</span>
				<Show when={!props.isSendingCode}>
					<Button
						type="button"
						onClick={props.onChangeEmail}
						appearance="ghost"
						tone="gray"
						size="xs"
						targetHeight={controlHeights.sm}
					>
						{t`Change email`}
					</Button>
				</Show>
			</dd>
		</dl>
	)
}

export function ForgotPasswordPage() {
	const { t } = useLingui()
	const nav = useNavigate()
	const uiStore = createResetPasswordUiStore()
	const shouldShowSessionWarning = hasResetPasswordSessionWarning()
	const form = createForm({
		schema: VerifyResetCodeSchema,
		validate: "submit",
		revalidate: "input",
		initialInput: {
			email: untrack(() => getResetPasswordEmail()),
		},
	})

	onMount(() => {
		clearResetPasswordSession()
		clearResetPasswordSuccess()
		clearResetPasswordSessionWarning()
	})

	const emailValue = () => getInput(form).email
	const codeValue = () => getInput(form).code ?? ""
	const trimmedEmailValue = () => emailValue()?.trim() ?? ""
	const emailSchemaMessages = () => ({
		required: t`Email is required`,
		invalid: t`Invalid email`,
	})
	const codeSchemaMessages = () => ({
		length: t`Verification code must be 6 digits`,
		invalid: t`Invalid verification code`,
	})
	const emailErrors = () =>
		getEmailErrors(trimmedEmailValue(), emailSchemaMessages())
	const codeErrors = () => getCodeErrors(codeValue(), codeSchemaMessages())
	const isEmailValid = () => emailErrors() === null
	const isCodeValid = () => codeErrors() === null
	const isVerifyStep = () =>
		uiStore.state.isSendingCode || uiStore.state.hasSentCode
	const isSubmitDisabled = () =>
		form.isSubmitting
		|| uiStore.state.isSendingCode
		|| uiStore.state.isVerifyingCode
		|| (!isVerifyStep() && !isEmailValid())
		|| (isVerifyStep() && !isCodeValid())
	const continueButtonType = () => (isVerifyStep() ? "submit" : "button")
	const codeExpiryStatus = () => {
		const minutes = uiStore.state.verificationCodeExpiresMinutes
		if (minutes === undefined) return

		return t({
			message: plural(minutes, {
				one: "Codes expire in # minute",
				other: "Codes expire in # minutes",
			}),
		})
	}

	const handleEmailChange = () => {
		setErrors(form, {
			path: ["email"],
			errors: emailErrors(),
		})
	}

	const handleEmailKeyDown = (event: KeyboardEvent) => {
		if (event.key !== "Enter" || isVerifyStep()) return
		event.preventDefault()
		if (isSubmitDisabled()) return
		void handleSendCode()
	}

	const handleCodeInput = () => {
		setErrors(form, {
			path: ["code"],
			errors: codeErrors(),
		})
	}

	let cooldownTimer: ReturnType<typeof globalThis.setInterval> | undefined

	const clearCooldownTimer = () => {
		if (cooldownTimer === undefined) return
		globalThis.clearInterval(cooldownTimer)
		cooldownTimer = undefined
	}

	onCleanup(clearCooldownTimer)

	const startCooldown = (seconds: number) => {
		uiStore.setCooldown(seconds)

		if (cooldownTimer !== undefined) {
			clearCooldownTimer()
		}

		if (seconds <= 0) return

		const tickCooldown = uiStore.tickCooldown
		const isCoolingDown = uiStore.isCoolingDown
		cooldownTimer = globalThis.setInterval(() => {
			tickCooldown()
			if (!isCoolingDown() && cooldownTimer !== undefined) {
				clearCooldownTimer()
			}
		}, 1000)
	}

	const resetSendCodeFlow = () => {
		clearCooldownTimer()
		uiStore.resetSendCodeFlow()
		setInput(form, {
			input: {
				email: getInput(form).email ?? "",
				code: "",
			},
		})
	}

	const handleSendCode = async () => {
		if (uiStore.state.isSendingCode || uiStore.isCoolingDown()) return

		const email = trimmedEmailValue()
		if (email.length === 0) return
		saveResetPasswordEmail(email)

		await sendResetCode({
			email,
			forgotPassword: requestForgotPassword,
			startCooldown,
			uiStore,
			requestFailedMessage: t`Request failed`,
		})
	}

	const handleVerifyCode = async (values: VerifyResetCodeValues) => {
		const email = values.email.trim()

		await verifyResetCode({
			email,
			code: values.code,
			verifyResetCode: requestVerifyResetCode,
			requestFailedMessage: t`Request failed`,
			onSuccess: async (session) => {
				saveResetPasswordEmail(email)
				saveResetPasswordSession(session)
				await nav({ to: "/auth/reset-password" })
			},
			uiStore,
		})
	}

	const handleSubmit = async (values: VerifyResetCodeValues) => {
		if (isVerifyStep()) {
			await handleVerifyCode(values)
			return
		}

		await handleSendCode()
	}

	return (
		<AuthPage title={t`Forgot password`}>
			<Form
				of={form}
				onSubmit={handleSubmit}
				{...stylex.attrs(authStyles.form)}
			>
				<div {...stylex.attrs(authStyles.formContent)}>
					<div {...stylex.attrs(authStyles.fields)}>
						<Show when={shouldShowSessionWarning}>
							<div {...stylex.attrs(styles.instructions)}>
								{t`Your reset session is no longer valid. Verify a new code to continue`}
							</div>
						</Show>

						<Switch>
							<Match when={isVerifyStep() && isEmailValid()}>
								<>
									<VerifyStepHeader
										email={trimmedEmailValue()}
										isSendingCode={uiStore.state.isSendingCode}
										onChangeEmail={resetSendCodeFlow}
									/>
									<Field
										of={form}
										path={["code"]}
									>
										{(field) => (
											<VerificationCodeField
												field={field}
												onInput={handleCodeInput}
												action={
													<Button
														type="button"
														disabled={
															form.isSubmitting
															|| uiStore.state.isSendingCode
															|| uiStore.isCoolingDown()
														}
														onClick={() => void handleSendCode()}
														appearance="outline"
														tone="gray"
														size="sm"
														targetHeight={controlHeights.sm}
														styles={styles.resend}
													>
														{uiStore.state.isSendingCode
															? t`Sending...`
															: uiStore.isCoolingDown()
																? t`Resend (${uiStore.state.cooldownSeconds}s)`
																: t`Resend code`}
													</Button>
												}
											/>
										)}
									</Field>
								</>
							</Match>
							<Match when={true}>
								<Field
									of={form}
									path={["email"]}
								>
									{(field) => (
										<EmailField
											field={field}
											disabled={uiStore.state.isSendingCode}
											onChange={handleEmailChange}
											onKeyDown={handleEmailKeyDown}
										/>
									)}
								</Field>
							</Match>
						</Switch>
					</div>
					<Show when={codeExpiryStatus()}>
						{(status) => (
							<div {...stylex.attrs(styles.resendStatus)}>{status()}</div>
						)}
					</Show>

					<FormComp.ErrorMessage styles={authStyles.formError}>
						{uiStore.state.sendCodeError}
					</FormComp.ErrorMessage>
					<FormComp.ErrorMessage styles={authStyles.formError}>
						{uiStore.state.verifyCodeError}
					</FormComp.ErrorMessage>
				</div>

				<div {...stylex.attrs(authStyles.actions)}>
					<Button
						type={continueButtonType()}
						disabled={isSubmitDisabled()}
						onClick={() => {
							if (!isVerifyStep()) void handleSendCode()
						}}
						appearance="solid"
						tone="reimu"
						size="sm"
						styles={authStyles.submitButton}
					>
						{t`Continue`}
					</Button>
				</div>
			</Form>
			<div {...stylex.attrs(styles.signinPrompt)}>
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
