import * as stylex from "@stylexjs/stylex"
import { createFileRoute, useNavigate } from "@tanstack/solid-router"
import type { ArrayElement } from "@thc/toolkit/types"
import {
	createMemo,
	createRenderEffect,
	createSignal,
	For,
	Show,
} from "solid-js"
import * as v from "valibot"

import { Badge } from "~/component/atomic/Badge"
import { inputStyles } from "~/component/atomic/Input"
import { Button } from "~/component/atomic/button"
import type {
	CorrectionDetail,
	CorrectionDiff,
	CorrectionHistoryItem,
	CorrectionSubmissionSummary,
} from "~/hey-api"
import {
	compareCorrectionsOptions,
	entityCorrectionsOptions,
	getCorrectionOptions,
	getCorrectionSubmissionsOptions,
} from "~/hey-api/@tanstack/solid-query.gen"
import {
	AUTHOR_KAZE,
	MOCK_CORRECTION_COMPARE,
	MOCK_CORRECTION_DETAIL,
	MOCK_CORRECTION_HISTORY,
	MOCK_CORRECTION_ID,
	MOCK_CORRECTION_SUBMISSIONS,
} from "~/mock/correction"
import { QUERY_CLIENT } from "~/state/tanstack"
import { palette } from "~/style/color/palette.stylex"
import {
	radius,
	fonts,
	lineHeights,
	fontSizes,
	px,
} from "~/style/tokens.stylex"
import { CorrectionDetailPage } from "~/view/correction/Detail"
import { entityPath } from "~/view/correction/entityMap"

const styles = stylex.create({
	selectedScenario: {
		boxShadow: "0 1px 3px 0 rgb(0 0 0 / 0.1), 0 1px 2px -1px rgb(0 0 0 / 0.1)",
	},
	compareInput: {
		appearance: "textfield",
		WebkitAppearance: {
			default: null,
			"::-webkit-outer-spin-button": "none",
			"::-webkit-inner-spin-button": "none",
		},
		margin: {
			default: null,
			"::-webkit-outer-spin-button": 0,
			"::-webkit-inner-spin-button": 0,
		},
		height: px[36],
		paddingInline: px[8],
		fontFamily: fonts.mono,
		fontSize: fontSizes.xs,
		lineHeight: lineHeights.xs,
	},
	panelPosition: {
		position: "fixed",
		right: px[16],
		bottom: px[16],
		zIndex: 50,
		maxWidth: "calc(100vw - 2rem)",
	},
	panel: {
		display: "flex",
		maxWidth: "420px",
		flexDirection: "column",
		gap: px[12],
		borderRadius: radius.md,
		borderStyle: "solid",
		borderWidth: "1px",
		borderColor: palette.slate[300],
		backgroundColor: `color-mix(in oklab, ${palette.white} 85%, transparent)`,
		padding: px[12],
		boxShadow: `inset 0 0 0 1px color-mix(in oklab, ${palette.slate[200]} 60%, transparent), 0 30px 80px -50px rgba(0,0,0,0.35)`,
		backdropFilter: "blur(12px)",
	},
	panelHeader: {
		display: "flex",
		alignItems: "center",
		justifyContent: "space-between",
		gap: px[12],
	},
	heading: { minWidth: "0rem" },
	scenarioHeading: { display: "flex", alignItems: "center", gap: px[12] },
	eyebrow: {
		fontSize: fontSizes.xs,
		lineHeight: lineHeights.xs,
		fontWeight: 500,
		letterSpacing: "0.18em",
		color: palette.slate[500],
	},
	subtitle: {
		marginTop: px[4],
		fontSize: fontSizes.xs,
		lineHeight: lineHeights.xs,
		color: palette.slate[600],
	},
	toggle: { flexShrink: 0, paddingInline: px[8] },
	controls: { display: "flex", flexDirection: "column", gap: px[12] },
	fieldLabel: {
		fontSize: "11px",
		fontWeight: 500,
		letterSpacing: "0.22em",
		color: palette.slate[500],
	},
	scenarioOptions: {
		scrollbarWidth: "none",
		display: { default: "flex", "::-webkit-scrollbar": "none" },
		flexWrap: "wrap",
		gap: px[8],
	},
	fields: {
		display: "grid",
		gridTemplateColumns: {
			default: "repeat(1, minmax(0, 1fr))",
			"@media (min-width: 40rem)": "repeat(2, minmax(0, 1fr))",
		},
		gap: px[12],
	},
	field: { display: "flex", flexDirection: "column", gap: px[6] },
	quickPicks: { display: "flex", flexWrap: "wrap", gap: px[8] },
	idButton: { paddingInline: px[12], fontFamily: fonts.mono },
	muted: {
		fontSize: fontSizes.xs,
		lineHeight: lineHeights.xs,
		color: palette.slate[500],
	},
	routePath: { fontFamily: fonts.mono },
	action: { paddingInline: px[12] },
	scenarioFieldChild: {
		marginBlockEnd: { default: null, ":not(:last-child)": px[6] },
	},
})

type MockScenarioData = {
	detail: CorrectionDetail
	submissions: CorrectionSubmissionSummary[]
	history: CorrectionHistoryItem[]
	compare: Record<number, CorrectionDiff>
}

const SCENARIO_KEYS = [
	"pending_update",
	"approved_update",
	"closed_update",
	"approved_create",
	"closed_delete",
] as const

type ScenarioKey = ArrayElement<typeof SCENARIO_KEYS>

type MockScenario = {
	key: ScenarioKey
	label: string
	caption: string
	tone: "Slate" | "Blue" | "Green" | "Reimu" | "Marisa" | "Gray"
	data: MockScenarioData
}

const BUTTON_TONE = {
	Slate: "slate",
	Blue: "blue",
	Green: "green",
	Reimu: "reimu",
	Marisa: "marisa",
	Gray: "gray",
} as const

const HANDLED_AT = "2025-12-30T12:05:00+08:00"
const HANDLED_USERS: CorrectionDetail["users"] = [
	...MOCK_CORRECTION_DETAIL.users,
	{ ...AUTHOR_KAZE, role: "Moderator" },
]

const PENDING_UPDATE: MockScenarioData = {
	detail: {
		...MOCK_CORRECTION_DETAIL,
		status: "Pending",
		type: "Update",
		handled_at: null,
	},
	submissions: MOCK_CORRECTION_SUBMISSIONS,
	history: MOCK_CORRECTION_HISTORY,
	compare: MOCK_CORRECTION_COMPARE,
}

const APPROVED_UPDATE: MockScenarioData = {
	...PENDING_UPDATE,
	detail: {
		...PENDING_UPDATE.detail,
		status: "Approved",
		review: null,
		users: HANDLED_USERS,
		handled_at: HANDLED_AT,
	},
	history: MOCK_CORRECTION_HISTORY.map((item) =>
		item.id === MOCK_CORRECTION_ID
			? Object.assign(item, {
					handled_at: HANDLED_AT,
				})
			: item,
	),
}

const CLOSED_UPDATE: MockScenarioData = {
	...PENDING_UPDATE,
	detail: {
		...PENDING_UPDATE.detail,
		status: "Closed",
		review: null,
		handled_at: HANDLED_AT,
	},
	history: MOCK_CORRECTION_HISTORY.map((item) =>
		item.id === MOCK_CORRECTION_ID
			? Object.assign(item, {
					handled_at: HANDLED_AT,
				})
			: item,
	),
}

const APPROVED_CREATE: MockScenarioData = {
	...PENDING_UPDATE,
	detail: {
		...PENDING_UPDATE.detail,
		status: "Approved",
		review: null,
		type: "Create",
		users: HANDLED_USERS,
		handled_at: HANDLED_AT,
		proposed_changes: [
			{
				path: "name",
				after: "ZUN (Team Shanghai Alice)",
			},
			{
				path: "localized_names[ja]",
				after: "上海アリス幻樂団",
			},
			{
				path: "links",
				after: ["https://example.com", "https://twitter.com/placeholder"],
			},
		],
	},
	history: [
		{
			id: MOCK_CORRECTION_ID,
			type: "Create",
			created_at: PENDING_UPDATE.detail.created_at,
			handled_at: HANDLED_AT,
			description: "Initial artist entry with localized names and links.",
			author: {
				id: 7,
				name: "Kaze Ito",
			},
		},
	],
	compare: {},
}

const CLOSED_DELETE: MockScenarioData = {
	...PENDING_UPDATE,
	detail: {
		...PENDING_UPDATE.detail,
		status: "Closed",
		review: null,
		type: "Delete",
		users: HANDLED_USERS,
		handled_at: HANDLED_AT,
		proposed_changes: [
			{
				path: "name",
				before: "ZUN (Team Shanghai Alice)",
			},
			{
				path: "profile_image_url",
				before: "/artist/zun.png",
			},
			{
				path: "links",
				before: ["https://example.com", "https://twitter.com/placeholder"],
			},
		],
	},
}

const SCENARIOS = [
	{
		key: "pending_update",
		label: "Pending · Update",
		caption: "Default baseline: compare + history + submissions.",
		tone: "Slate",
		data: PENDING_UPDATE,
	},
	{
		key: "approved_update",
		label: "Approved · Update",
		caption: "Header + status tone after handling.",
		tone: "Green",
		data: APPROVED_UPDATE,
	},
	{
		key: "closed_update",
		label: "Closed · Update",
		caption: "Closed by the author without a moderator.",
		tone: "Reimu",
		data: CLOSED_UPDATE,
	},
	{
		key: "approved_create",
		label: "Approved · Create",
		caption: "New entity with no previous values.",
		tone: "Blue",
		data: APPROVED_CREATE,
	},
	{
		key: "closed_delete",
		label: "Closed · Delete",
		caption: "Removed fields have no new value.",
		tone: "Marisa",
		data: CLOSED_DELETE,
	},
] satisfies [MockScenario, ...MockScenario[]]

const DEFAULT_SCENARIO_KEY = SCENARIO_KEYS[0]

const searchSchema = v.object({
	compare: v.optional(v.number()),
	scenario: v.optional(v.picklist(SCENARIO_KEYS)),
})

export const Route = createFileRoute("/correction/mock")({
	component: RouteComponent,
	validateSearch: searchSchema,
})

function seedCorrectionQueries(data: MockScenarioData) {
	QUERY_CLIENT.setQueryData(
		getCorrectionOptions({ path: { id: MOCK_CORRECTION_ID } }).queryKey,
		{ status: "Ok", data: data.detail },
	)
	QUERY_CLIENT.setQueryData(
		getCorrectionSubmissionsOptions({
			path: { id: MOCK_CORRECTION_ID },
		}).queryKey,
		{ status: "Ok", data: data.submissions },
	)
	QUERY_CLIENT.setQueryData(
		entityCorrectionsOptions({
			path: entityPath(data.detail.entity_type, data.detail.entity_id),
		}).queryKey,
		{ status: "Ok", data: data.history },
	)

	const compareEntries = Object.entries(data.compare)
	for (const [compareIdRaw, diff] of compareEntries) {
		const compareId = Number(compareIdRaw)
		QUERY_CLIENT.setQueryData(
			compareCorrectionsOptions({
				path: { id1: compareId, id2: MOCK_CORRECTION_ID },
			}).queryKey,
			{ status: "Ok", data: diff },
		)
	}
}

function RouteComponent() {
	const search = Route.useSearch()
	const navigate = useNavigate()
	const [collapsed, setCollapsed] = createSignal(false)
	const controlPanelId = "correction-mock-controls"

	const activeScenarioKey = createMemo<ScenarioKey>(() => {
		const scenario = search().scenario
		if (scenario) return scenario
		return DEFAULT_SCENARIO_KEY
	})

	const activeScenario = createMemo(
		() =>
			SCENARIOS.find((scenario) => scenario.key === activeScenarioKey())
			?? SCENARIOS[0],
	)

	createRenderEffect(() => seedCorrectionQueries(activeScenario().data))

	const compareIds = createMemo(() => {
		const compareEntries = Object.keys(activeScenario().data.compare)
		return compareEntries
			.map(Number)
			.filter((value) => Number.isFinite(value))
			.toSorted((a, b) => b - a)
	})

	const setScenario = (key: ScenarioKey) => {
		void navigate({
			to: "/correction/mock",
			search: (prev) => ({
				...prev,
				scenario: key,
				compare: undefined,
			}),
		})
	}

	const setCompare = (value: number | undefined) => {
		void navigate({
			to: "/correction/mock",
			search: (prev) => ({
				...prev,
				compare: value,
			}),
		})
	}

	const onCompareInputChange = (event: Event) => {
		const currentTarget = event.currentTarget
		if (!(currentTarget instanceof HTMLInputElement)) return

		const raw = currentTarget.value.trim()
		const next = raw.length > 0 ? Number(raw) : undefined
		setCompare(Number.isFinite(next ?? Number.NaN) ? next : undefined)
	}

	const toggleCollapsed = () => setCollapsed((prev) => !prev)

	const reset = () => {
		void navigate({
			to: "/correction/mock",
			search: () => ({
				scenario: DEFAULT_SCENARIO_KEY,
				compare: undefined,
			}),
		})
	}

	return (
		<>
			<div {...stylex.attrs(styles.panelPosition)}>
				<section
					aria-label="Correction mock controls"
					{...stylex.attrs(styles.panel)}
				>
					<div {...stylex.attrs(styles.panelHeader)}>
						<div {...stylex.attrs(styles.heading)}>
							<div {...stylex.attrs(styles.scenarioHeading)}>
								<div {...stylex.attrs(styles.eyebrow)}>CORRECTION LAB</div>
								<Badge color={activeScenario().tone}>
									{activeScenario().label}
								</Badge>
							</div>
							<div {...stylex.attrs(styles.subtitle)}>
								{activeScenario().caption}
							</div>
						</div>
						<Button
							aria-controls={controlPanelId}
							aria-expanded={!collapsed()}
							onClick={toggleCollapsed}
							appearance="ghost"
							tone="slate"
							size="xs"
							styles={styles.toggle}
						>
							{collapsed() ? "Expand" : "Collapse"}
						</Button>
					</div>

					<Show when={!collapsed()}>
						<div
							id={controlPanelId}
							{...stylex.attrs(styles.controls)}
						>
							<div>
								<div
									{...stylex.attrs(
										styles.fieldLabel,
										styles.scenarioFieldChild,
									)}
								>
									SCENARIO
								</div>
								<div
									{...stylex.attrs(
										styles.scenarioOptions,
										styles.scenarioFieldChild,
									)}
								>
									<For each={SCENARIOS}>
										{(item) => (
											<Button
												onClick={() => setScenario(item.key)}
												appearance={
													activeScenarioKey() === item.key ? "solid" : "soft"
												}
												tone={
													activeScenarioKey() === item.key
														? BUTTON_TONE[item.tone]
														: "slate"
												}
												size="xs"
												styles={[
													styles.action,
													activeScenarioKey() === item.key
														&& styles.selectedScenario,
												]}
											>
												{item.label}
											</Button>
										)}
									</For>
								</div>
							</div>

							<div {...stylex.attrs(styles.fields)}>
								<label {...stylex.attrs(styles.field)}>
									<div {...stylex.attrs(styles.fieldLabel)}>COMPARE ID</div>
									<input
										type="number"
										aria-label="Compare ID"
										inputmode="numeric"
										{...stylex.attrs(inputStyles.like, styles.compareInput)}
										placeholder="(empty = baseline)"
										value={search().compare ?? ""}
										onChange={onCompareInputChange}
									/>
								</label>

								<div {...stylex.attrs(styles.field)}>
									<div {...stylex.attrs(styles.fieldLabel)}>QUICK PICKS</div>
									<div {...stylex.attrs(styles.quickPicks)}>
										<Button
											onClick={() => setCompare(undefined)}
											appearance={search().compare ? "soft" : "solid"}
											tone={search().compare ? "slate" : "blue"}
											size="xs"
											styles={styles.idButton}
										>
											none
										</Button>
										<For each={compareIds()}>
											{(value) => (
												<Button
													onClick={() => setCompare(value)}
													appearance={
														search().compare === value ? "solid" : "soft"
													}
													tone={search().compare === value ? "reimu" : "slate"}
													size="xs"
													styles={styles.idButton}
												>
													#{value}
												</Button>
											)}
										</For>
										<Show when={compareIds().length === 0}>
											<span {...stylex.attrs(styles.muted)}>
												No compare baselines.
											</span>
										</Show>
									</div>
								</div>
							</div>

							<div {...stylex.attrs(styles.panelHeader)}>
								<div {...stylex.attrs(styles.muted)}>
									Route:{" "}
									<span {...stylex.attrs(styles.routePath)}>
										/correction/mock
									</span>
								</div>
								<Button
									onClick={reset}
									appearance="ghost"
									tone="slate"
									size="xs"
									styles={styles.action}
								>
									Reset
								</Button>
							</div>
						</div>
					</Show>
				</section>
			</div>

			<CorrectionDetailPage
				correctionId={MOCK_CORRECTION_ID}
				compareId={search().compare}
				onCompareIdChange={setCompare}
			/>
		</>
	)
}
