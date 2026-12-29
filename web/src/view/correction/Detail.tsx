import { msg } from "@lingui/core/macro"
import { Trans, useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { useMutation, useQuery, useQueryClient } from "@tanstack/solid-query"
import { Link } from "@tanstack/solid-router"
import { createMemo, createSignal, For, Match, Show, Switch } from "solid-js"
import type { JSX } from "solid-js"

import { inputStyles } from "~/component/atomic/Input"
import { Avatar } from "~/component/atomic/avatar"
import { Button, buttonStyleAttrs } from "~/component/atomic/button"
import { Select } from "~/component/atomic/form/select"
import { AlertDialog } from "~/component/dialog/AlertDialog"
import { useInvalidReferenceMessage } from "~/component/form/InvalidReferenceLabel"
import { showToast } from "~/component/toast"
import { ARTIST_TYPE_LABELS } from "~/domain/artist/constants"
import { ENTITY_TYPE_LABELS } from "~/domain/entity/constants"
import { entityPath } from "~/domain/entity/path"
import type {
	CorrectionDetail,
	CorrectionRole,
	CorrectionStatus,
	CorrectionType,
	EntityType,
	GetCorrectionResponse,
	ReviewIssue,
} from "~/hey-api"
import {
	entityCorrectionsOptions,
	getCorrectionQueryKey,
	setCorrectionSubscriptionMutation,
} from "~/hey-api/@tanstack/solid-query.gen"
import { PageLayout } from "~/layout/PageLayout"
import { useCurrentUser } from "~/state/user"
import { palette } from "~/style/color/palette.stylex"
import { link } from "~/style/link"
import { surfaceStyles } from "~/style/primitives"
import { colors, lineHeights, fontSizes, px } from "~/style/tokens.stylex"
import { formatTimestamp } from "~/utils/dateTime"
import { useEntityComments } from "~/view/comment/useEntityComments"

import { CorrectionComments } from "./CorrectionComments"
import { DiffEntries } from "./DiffEntries"
import { entityDetailRoute } from "./entityMap"
import { useCorrectionDetail } from "./useCorrectionDetail"
import type {
	CorrectionActionsModel,
	ChangeState,
	CorrectionReviewModel,
} from "./useCorrectionDetail"

const styles = stylex.create({
	headerChild: {
		marginBlockEnd: { default: null, ":not(:last-child)": px[16] },
	},
	heading: {
		display: "flex",
		flexWrap: "wrap",
		alignItems: "center",
		justifyContent: "space-between",
		columnGap: px[16],
		rowGap: px[8],
	},
	title: {
		fontSize: fontSizes["2xl"],
		lineHeight: lineHeights["2xl"],
		fontWeight: 300,
		letterSpacing: "-0.025em",
		color: colors.textPrimary,
	},
	metadata: {
		display: "flex",
		flexWrap: "wrap",
		columnGap: px[48],
		rowGap: px[12],
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: colors.textSecondary,
	},
	fieldLabel: {
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
		color: colors.textTertiary,
	},
	metadataLabel: {
		marginBlockEnd: px[4],
		color: colors.textTertiary,
	},
	author: {
		display: "inline-flex",
		alignItems: "center",
		gap: px[8],
		color: colors.textSecondary,
	},
	avatar: { width: px[20], height: px[20] },
	actionSection: {
		display: "flex",
		flexDirection: "column",
		alignItems: "flex-end",
		gap: px[8],
	},
	actions: {
		display: "flex",
		flexWrap: "wrap",
		justifyContent: "flex-end",
		gap: px[8],
	},
	actionError: {
		fontSize: fontSizes.xs,
		lineHeight: lineHeights.xs,
		color: palette.reimu[700],
	},
	reviewIssues: {
		listStyleType: "disc",
		paddingInlineStart: px[16],
	},
	pageLayout: {
		paddingTop: px[32],
		paddingRight: px[32],
		paddingBottom: px[32],
		paddingLeft: px[32],
	},
	detail: { display: "flex", flexDirection: "column", gap: px[24] },
	card: {
		overflow: "hidden",
		borderTopWidth: "1px",
		borderTopStyle: "solid",
		borderRightWidth: "1px",
		borderRightStyle: "solid",
		borderBottomWidth: "1px",
		borderBottomStyle: "solid",
		borderLeftWidth: "1px",
		borderLeftStyle: "solid",
		borderColor: palette.slate[300],
		paddingTop: 0,
		paddingRight: 0,
		paddingBottom: 0,
		paddingLeft: 0,
		boxShadow: "0 1px 2px 0 rgb(0 0 0 / 0.05)",
	},
	diffHeader: {
		borderBottomWidth: "1px",
		borderBottomStyle: "solid",
		display: "flex",
		flexWrap: "wrap",
		alignItems: "center",
		justifyContent: "space-between",
		gap: px[16],
		borderColor: palette.slate[300],
		paddingLeft: px[16],
		paddingRight: px[16],
		paddingTop: px[12],
		paddingBottom: px[12],
	},
	compare: {
		display: "flex",
		flexWrap: "wrap",
		alignItems: "center",
		gap: px[8],
	},
	compareSelect: {
		height: px[36],
		minWidth: px[208],
		paddingLeft: px[8],
		paddingRight: px[8],
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
	},
})

const CORRECTION_TYPE_LABELS = {
	Create: msg`Create`,
	Update: msg`Update`,
	Delete: msg`Delete`,
} satisfies Record<CorrectionType, ReturnType<typeof msg>>

const CORRECTION_STATUS_LABELS = {
	Pending: msg`Pending`,
	Approved: msg`Approved`,
	Closed: msg`Closed`,
} satisfies Record<CorrectionStatus, ReturnType<typeof msg>>

const CORRECTION_ROLE_LABELS = {
	Author: msg({ message: "Author", context: "Correction" }),
	Moderator: msg`Moderator`,
} satisfies Record<CorrectionRole, ReturnType<typeof msg>>

type CorrectionHeaderProps = {
	correction: CorrectionDetail
	actions?: JSX.Element
}

function CorrectionHeader(props: CorrectionHeaderProps) {
	const { t } = useLingui()
	const entityRoute = () => entityDetailRoute(props.correction.entity_type)
	const entityTypeText = () =>
		t(ENTITY_TYPE_LABELS[props.correction.entity_type]).toLowerCase()

	return (
		<header>
			<div {...stylex.attrs(styles.headerChild, styles.heading)}>
				<h1 {...stylex.attrs(styles.title)}>
					<Trans>
						Correction of {entityTypeText()}{" "}
						<Link
							class={stylex.attrs(link.base, link.withUnderline).class}
							to={entityRoute()}
							params={{ id: props.correction.entity_id.toString() }}
						>
							{props.correction.entity_name}
						</Link>
					</Trans>
				</h1>
				{props.actions}
			</div>

			<div {...stylex.attrs(styles.headerChild, styles.metadata)}>
				<div>
					<div {...stylex.attrs(styles.metadataLabel)}>{t`Type`}</div>
					<span>{t(CORRECTION_TYPE_LABELS[props.correction.type])}</span>
				</div>
				<For each={props.correction.users}>
					{(user) => (
						<div>
							<div {...stylex.attrs(styles.metadataLabel)}>
								{t(CORRECTION_ROLE_LABELS[user.role])}
							</div>
							<Link
								to="/profile/$username"
								params={{ username: user.name }}
								class={
									stylex.attrs(link.base, link.withUnderline, styles.author)
										.class
								}
							>
								<Avatar
									user={user}
									styles={styles.avatar}
								/>
								<span>{user.name}</span>
							</Link>
						</div>
					)}
				</For>
				<div>
					<div {...stylex.attrs(styles.metadataLabel)}>{t`Submitted at`}</div>
					<span>
						{formatTimestamp(props.correction.created_at, {
							emptyText: t`None`,
						})}
					</span>
				</div>
				<div>
					<div {...stylex.attrs(styles.metadataLabel)}>{t`Status`}</div>
					<span>{t(CORRECTION_STATUS_LABELS[props.correction.status])}</span>
				</div>
			</div>
		</header>
	)
}

type ConfirmActionButtonProps = {
	title: string
	description: string
	label: string
	tone: "green" | "reimu"
	appearance: "solid" | "soft"
	onConfirm: (() => void) | undefined
}

function ConfirmActionButton(props: ConfirmActionButtonProps) {
	const [open, setOpen] = createSignal(false)

	const confirm = () => {
		setOpen(false)
		props.onConfirm?.()
	}

	return (
		<AlertDialog
			open={open()}
			onOpenChange={setOpen}
			triggerAs={(triggerProps) => (
				<Button
					{...triggerProps}
					disabled={!props.onConfirm}
					appearance={props.appearance}
					tone={props.tone}
					size="sm"
				>
					{props.label}
				</Button>
			)}
			title={props.title}
			description={props.description}
			confirmText={props.label}
			onCancel={() => setOpen(false)}
			onConfirm={confirm}
		/>
	)
}

function CorrectionActions(props: CorrectionActionsModel) {
	const { t } = useLingui()

	return (
		<Show
			when={props.submissionId}
			keyed
		>
			<div {...stylex.attrs(styles.actions)}>
				<Show when={props.editLink}>
					{(linkProps) => (
						<Link
							{...linkProps()}
							{...buttonStyleAttrs({ size: "sm" })}
						>
							{t`Edit`}
						</Link>
					)}
				</Show>
				<Show when={props.role === "moderator" && props}>
					{(moderator) => (
						<ConfirmActionButton
							label={t`Approve`}
							title={t`Approve correction?`}
							description={t`This will apply the correction to the target entity.`}
							tone="green"
							appearance="solid"
							onConfirm={moderator().approve}
						/>
					)}
				</Show>
				<ConfirmActionButton
					label={t`Close correction`}
					title={t`Close correction?`}
					description={t`This will close the correction without applying the proposed changes.`}
					tone="reimu"
					appearance="soft"
					onConfirm={props.close}
				/>
			</div>
		</Show>
	)
}

function CorrectionReview(props: CorrectionReviewModel) {
	const { t } = useLingui()
	const invalidReferenceMessage = useInvalidReferenceMessage()

	const issueMessage = (issue: ReviewIssue) => {
		if (issue.kind === "InvalidReference")
			return invalidReferenceMessage(
				issue.reference.entity_type,
				issue.reference.id,
			)

		const reference = issue.reference
		const artistId = reference.artist_id
		if (reference.reason === "Missing")
			return invalidReferenceMessage("Artist", artistId)

		const expected = t(ARTIST_TYPE_LABELS[reference.expected])
		const actual = t(ARTIST_TYPE_LABELS[reference.actual])
		return t`Artist #${artistId} must have type “${expected}” for this membership. The current type is “${actual}”.`
	}

	return (
		<div {...stylex.attrs(styles.actionSection)}>
			<Show when={props.actions}>
				{(actions) => <CorrectionActions {...actions()} />}
			</Show>
			<Show when={props.upstreamChanges}>
				<div {...stylex.attrs(styles.actionError)}>
					{t`The published data differs from the submission baseline. Review and resubmit this correction before approval.`}
				</div>
			</Show>
			<Show when={props.issues.length > 0}>
				<div
					role="alert"
					{...stylex.attrs(styles.actionError)}
				>
					{t`Edit the correction to remove or replace invalid references before approval.`}
					<ul {...stylex.attrs(styles.reviewIssues)}>
						<For each={props.issues}>
							{(issue) => <li>{issueMessage(issue)}</li>}
						</For>
					</ul>
				</div>
			</Show>
			<Show when={props.errorMessage}>
				{(message) => (
					<div {...stylex.attrs(styles.actionError)}>{message()}</div>
				)}
			</Show>
		</div>
	)
}

type CorrectionSubscribeButtonProps = {
	correctionId: number
	isSubscribed: boolean
}

function CorrectionSubscribeButton(props: CorrectionSubscribeButtonProps) {
	const { t } = useLingui()
	const queryClient = useQueryClient()
	const userCtx = useCurrentUser()
	const mutation = useMutation(setCorrectionSubscriptionMutation)

	const toggle = () => {
		const correctionId = props.correctionId
		void mutation
			.mutateAsync({
				path: { id: correctionId },
				query: { subscribed: !props.isSubscribed },
			})
			// oxlint-disable-next-line promise/prefer-catch -- Only a rejected subscription request should show the failure toast.
			.then(
				userCtx.bindCurrentSession((response) => {
					queryClient.setQueryData<GetCorrectionResponse>(
						getCorrectionQueryKey({ path: { id: correctionId } }),
						(cached) => {
							if (!cached) return
							return {
								...cached,
								data: {
									...cached.data,
									is_subscribed: response.data.subscribed,
								},
							}
						},
					)
				}),
				userCtx.bindCurrentSession(() => {
					showToast({ tone: "error", title: t`Failed to update subscription` })
				}),
			)
	}

	return (
		<Button
			onClick={toggle}
			disabled={
				mutation.isPending || userCtx.session.status !== "authenticated"
			}
			appearance="soft"
			tone="reimu"
			size="sm"
		>
			{props.isSubscribed ? t`Unsubscribe` : t`Subscribe`}
		</Button>
	)
}

const COMPARE_BASELINE_VALUE = "__baseline__"

type CorrectionComparisonSelectProps = {
	correction: CorrectionDetail
	compareId?: number
	onCompareIdChange: (value: number | undefined) => void
}

function CorrectionComparisonSelect(props: CorrectionComparisonSelectProps) {
	const { t } = useLingui()
	const historyQuery = useQuery(() => ({
		...entityCorrectionsOptions({
			path: entityPath(
				props.correction.entity_type,
				props.correction.entity_id,
			),
		}),
		select: (response) => response.data,
		reconcile: false,
		throwOnError: true,
	}))

	const compareOptions = createMemo(() => {
		const items = historyQuery.data ?? []
		return items.filter((item) => item.id !== props.correction.id)
	})

	const compareSelectOptions = createMemo(() => [
		COMPARE_BASELINE_VALUE,
		...compareOptions().map((item) => item.id.toString()),
	])

	const getCompareLabel = (value: string) => {
		if (value === COMPARE_BASELINE_VALUE) return t`Submission baseline`
		const target = compareOptions().find((item) => item.id.toString() === value)
		if (!target) return value

		const type = t(CORRECTION_TYPE_LABELS[target.type])
		const date = formatTimestamp(target.handled_at ?? target.created_at, {
			emptyText: t`None`,
		})
		return `#${target.id} ${type} (${date})`
	}

	const changeCompareId = (value: string | undefined) => {
		const next =
			value === undefined || value === COMPARE_BASELINE_VALUE
				? undefined
				: Number(value)
		props.onCompareIdChange(next)
	}

	return (
		<label {...stylex.attrs(styles.compare)}>
			<span {...stylex.attrs(styles.fieldLabel)}>{t`Compare`}</span>
			<Select.Root<string>
				options={compareSelectOptions()}
				optionTextValue={getCompareLabel}
				value={props.compareId?.toString() ?? COMPARE_BASELINE_VALUE}
				onChange={changeCompareId}
			>
				<Select.Trigger styles={[inputStyles.like, styles.compareSelect]} />
				<Select.Content />
			</Select.Root>
		</label>
	)
}

function CorrectionChanges(props: {
	entityType: EntityType
	state: ChangeState
	onRefresh: () => void
}) {
	const { t } = useLingui()

	return (
		<Switch>
			<Match when={props.state.kind === "ready" && props.state.data}>
				{(changes) => (
					<DiffEntries
						entityType={props.entityType}
						changes={changes()}
					/>
				)}
			</Match>
			<Match when={props.state.kind === "loading"}>
				<output {...stylex.attrs(styles.diffHeader)}>{t`Loading...`}</output>
			</Match>
			<Match when={props.state.kind === "error" && props.state.reason}>
				{(reason) => (
					<output {...stylex.attrs(styles.diffHeader)}>
						<span {...stylex.attrs(styles.actionError)}>
							{reason() === "submissionMismatch"
								? t`The comparison and the correction refer to different submissions.`
								: t`Could not load the latest changes.`}
						</span>
						<Button
							appearance="soft"
							size="sm"
							onClick={props.onRefresh}
						>
							{t`Refresh`}
						</Button>
					</output>
				)}
			</Match>
		</Switch>
	)
}

type CorrectionDetailPageProps = {
	correctionId: number
	compareId?: number | null
	onCompareIdChange: (value: number | undefined) => void
}

export function CorrectionDetailPage(props: CorrectionDetailPageProps) {
	const { t } = useLingui()
	const queryClient = useQueryClient()
	const controller = useCorrectionDetail(props)

	return (
		<PageLayout styles={styles.pageLayout}>
			<Show
				when={controller.correction()}
				fallback={
					<div {...stylex.attrs(styles.fieldLabel)}>{t`Loading...`}</div>
				}
			>
				{(correction) => (
					<div {...stylex.attrs(styles.detail)}>
						<CorrectionHeader
							correction={correction()}
							actions={
								<>
									<Show when={correction().is_subscribed != null}>
										<CorrectionSubscribeButton
											correctionId={correction().id}
											isSubscribed={correction().is_subscribed ?? false}
										/>
									</Show>
									<Show when={controller.review()}>
										{(review) => <CorrectionReview {...review()} />}
									</Show>
								</>
							}
						/>
						<div {...stylex.attrs(surfaceStyles.card, styles.card)}>
							<div {...stylex.attrs(styles.diffHeader)}>
								<div {...stylex.attrs(styles.fieldLabel)}>
									{controller.compareId()
										? t`Comparison with an earlier correction`
										: t`Proposed changes`}
								</div>

								<CorrectionComparisonSelect
									correction={correction()}
									compareId={controller.compareId()}
									onCompareIdChange={props.onCompareIdChange}
								/>
							</div>

							<CorrectionChanges
								entityType={correction().entity_type}
								state={controller.changes()}
								onRefresh={controller.refresh}
							/>
						</div>

						<Show when={controller.review()?.upstreamChanges}>
							{(changes) => (
								<div {...stylex.attrs(surfaceStyles.card, styles.card)}>
									<div {...stylex.attrs(styles.diffHeader)}>
										<div {...stylex.attrs(styles.fieldLabel)}>
											{t`Published data compared with the submission baseline`}
										</div>
									</div>
									<DiffEntries
										entityType={correction().entity_type}
										changes={changes()}
									/>
								</div>
							)}
						</Show>

						<Show
							when={correction().id}
							keyed
						>
							{(correctionId) => {
								const model = useEntityComments(() => ({
									entityType: "correction",
									entityId: correctionId,
									onCommentCreated: () => {
										void queryClient.invalidateQueries({
											queryKey: getCorrectionQueryKey({
												path: { id: correctionId },
											}),
										})
									},
									initialPage: {
										data: correction().comments,
										updatedAt: controller.updatedAt(),
									},
								}))

								return <CorrectionComments model={model} />
							}}
						</Show>
					</div>
				)}
			</Show>
		</PageLayout>
	)
}
