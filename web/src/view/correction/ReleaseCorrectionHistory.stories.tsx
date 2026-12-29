import * as stylex from "@stylexjs/stylex"
import { QueryClient, QueryClientProvider } from "@tanstack/solid-query"
import {
	createMemoryHistory,
	createRootRoute,
	createRoute,
	createRouter,
	Link,
	RouterProvider,
} from "@tanstack/solid-router"
import { ArrowLeftIcon } from "@thc/icons/radix"
import type { ArrayElement } from "@thc/toolkit/types"
import {
	createRenderEffect,
	lazy,
	onCleanup,
	onMount,
	Show,
	Suspense,
} from "solid-js"
import type { Meta, StoryObj } from "storybook-solidjs-vite"

import { controlIconStyles } from "~/component/atomic/controlSpacing"
import { entityPath } from "~/domain/entity/path"
import type {
	CorrectionDetail,
	CorrectionDiff,
	CorrectionHistoryItem,
} from "~/hey-api"
import {
	compareCorrectionsOptions,
	entityCorrectionsOptions,
	getCorrectionOptions,
} from "~/hey-api/@tanstack/solid-query.gen"
import { PageLayout } from "~/layout/PageLayout"
import { Route as CorrectionRoute } from "~/route/correction/$id"
import { withStoryApi } from "~/storybook/api"
import { CRADLE_RELEASE } from "~/storybook/release"
import { link } from "~/style/link"
import { fontSizes, lineHeights, px } from "~/style/tokens.stylex"
import { StoryLayout, withStoryRouter } from "~/utils/adapter/storybook"
import { withStoryState } from "~/utils/adapter/storybook-state"

import { CorrectionDetailPage } from "./Detail"
import { EntityCorrectionListPage } from "./EntityCorrectionListPage"
import { ReleaseCorrectionHistoryPage } from "./ReleaseCorrectionHistoryPage"

const ScootchInspector = lazy(async () => {
	const { ScootchPreview } = await import("~/storybook/ScootchPreview")
	return { default: ScootchPreview }
})

const history: (CorrectionHistoryItem & { submission_id: number })[] = [
	{
		id: 104,
		submission_id: 5012,
		type: "Update",
		created_at: "2025-12-29T09:12:00+08:00",
		handled_at: "2025-12-29T10:03:00+08:00",
		description:
			"Corrected arranger credits for three tracks on Club Remixes Side.",
		author: { id: 7, name: "Kaze Ito" },
	},
	{
		id: 98,
		submission_id: 4977,
		type: "Update",
		created_at: "2025-12-12T16:45:00+08:00",
		handled_at: "2025-12-14T11:03:00+08:00",
		description:
			"Added the original catalog number and the label’s release page.",
		author: { id: 12, name: "Rin Hoshino" },
	},
	{
		id: 90,
		submission_id: 4890,
		type: "Update",
		created_at: "2025-11-14T15:37:00+08:00",
		handled_at: "2025-11-16T08:30:00+08:00",
		description:
			"Split the track list into Acoustic Side and Club Remixes Side.",
		author: { id: 19, name: "Mika Arisato" },
	},
	{
		id: 82,
		submission_id: 4831,
		type: "Create",
		created_at: "2025-11-02T10:18:00+08:00",
		handled_at: "2025-11-05T08:30:00+08:00",
		description: "Added the release, track list, and Comic Market 66 event.",
		author: { id: 19, name: "Mika Arisato" },
	},
]

const edgeCaseDetails: Partial<
	Record<number, Pick<CorrectionHistoryItem, "author" | "description">>
> = {
	104: {
		author: { id: 7, name: "風の栞" },
		description: [
			"会場頒布版のブックレットとサークルによる訂正告知を照合し、Club Remixes Side の3曲の編曲者表記を修正しました。ブックレットでは原曲の作曲者と今回の編曲者が同じ欄に並んでいるため、告知に記載された担当者を曲ごとに確認しました。",
			"原曲名と作曲者の表記はブックレットのままです。再版で追加されたクレジットは、今回確認した初版の収録内容には含めていません。",
		].join("\n\n"),
	},
	98: {
		author: { id: 12, name: "凛" },
		description: "品番を追記。",
	},
	90: {
		author: {
			id: 19,
			name: "GensokyoIndependentDoujinMusicCatalogPreservationCreditsArchive",
		},
		description: "",
	},
	82: {
		author: { id: 21, name: "Mika_Arisato" },
		description:
			"Added the original Comic Market 66 release and track list. The track order came from the scan named CradleTouhouGengakuShitenComicMarket66OriginalPressingTrayCardAndSpineScan.png.",
	},
}

const historyDatasets = {
	Demo: history,
	"Edge cases": history.map((item) => ({
		...item,
		...edgeCaseDetails[item.id],
	})),
	"Single record": history.slice(-1),
	Empty: [],
}

const originalTracks = CRADLE_RELEASE.tracks.map((track, index) => ({
	title: track.song.title,
	track_number: index + 1,
}))
const groupedTracks = CRADLE_RELEASE.tracks.map((track) => ({
	title: track.song.title,
	track_number: track.track_number,
	disc_id: track.disc_id,
}))
const releaseChanges: Record<number, CorrectionDiff["changes"]> = {
	104: [17, 18, 19].map((index) => ({
		path: `credits[${index}]`,
		after: CRADLE_RELEASE.credits[index],
	})),
	98: [
		{
			path: "catalog_numbers",
			before: [],
			after: CRADLE_RELEASE.catalog_nums,
		},
		{
			path: "links",
			before: CRADLE_RELEASE.links.slice(1),
			after: CRADLE_RELEASE.links,
		},
	],
	90: [
		{
			path: "discs",
			before: [],
			after: CRADLE_RELEASE.discs.map(({ id, name }) => ({ id, name })),
		},
		{
			path: "tracks",
			before: originalTracks,
			after: groupedTracks,
		},
	],
	82: [
		{ path: "title", after: CRADLE_RELEASE.title },
		{
			path: "tracks",
			after: originalTracks,
		},
		{
			path: "release_events",
			after: CRADLE_RELEASE.events,
		},
	],
}

function changesForCorrection(id: number) {
	const changes = releaseChanges[id]
	if (!changes) {
		throw new Error(`Missing release diff fixture for correction ${id}`)
	}
	return changes
}

function releaseDiff(
	base: ArrayElement<typeof history>,
	target: ArrayElement<typeof history>,
): CorrectionDiff {
	const targetIndex = history.indexOf(target)
	const baseIndex = history.indexOf(base)
	const changes = new Map<string, CorrectionDiff["changes"][number]>()
	for (const item of history
		.slice(Math.min(targetIndex, baseIndex), Math.max(targetIndex, baseIndex))
		.toReversed()) {
		for (const change of changesForCorrection(item.id)) {
			const existing = changes.get(change.path)
			changes.set(change.path, {
				...change,
				before: existing ? existing.before : change.before,
			})
		}
	}
	return {
		entity_id: CRADLE_RELEASE.id,
		entity_type: "Release",
		base_correction_id: base.id,
		base_submission_id: base.submission_id,
		target_correction_id: target.id,
		target_submission_id: target.submission_id,
		changes: Array.from(changes.values(), (change) =>
			baseIndex < targetIndex
				? { ...change, before: change.after, after: change.before }
				: change,
		),
	}
}

const responses: Record<string, Response> = {
	"/api/profile": Response.json({ status: "Unauthorized" }, { status: 401 }),
}
for (const item of history) {
	responses[`/api/correction/${item.id}/comments`] = Response.json({
		status: "Ok",
		data: { items: [], next_cursor: null, active_count: 0 },
	})
}

const styles = stylex.create({
	canvas: { minBlockSize: "100dvh" },
	inspectorClearance: {
		paddingBlockStart: {
			default: null,
			"@container (max-width: 40rem)": px[64],
		},
	},
	navigation: {
		paddingTop: px[16],
		paddingInline: px[32],
	},
	backLink: {
		display: "inline-flex",
		alignItems: "center",
		gap: px[8],
		minHeight: px[28],
		fontSize: fontSizes.sm,
		lineHeight: lineHeights.sm,
	},
	icon: { display: "block", width: px[14], height: px[14] },
})

function Inspector(props: { enabled: boolean }) {
	return (
		<Show when={import.meta.env.DEV && props.enabled}>
			<Suspense>
				<ScootchInspector />
			</Suspense>
		</Show>
	)
}

type HistoryArgs = {
	dataset: keyof typeof historyDatasets
	scootch: boolean
}

function CurrentHistory(props: HistoryArgs) {
	const queryClient = new QueryClient({
		defaultOptions: { queries: { staleTime: Infinity } },
	})
	createRenderEffect(() => {
		queryClient.setQueryData(
			entityCorrectionsOptions({
				path: entityPath("Release", CRADLE_RELEASE.id),
			}).queryKey,
			{ status: "Ok", data: historyDatasets[props.dataset] },
		)
	})

	return (
		<>
			<QueryClientProvider client={queryClient}>
				<EntityCorrectionListPage
					entityType="Release"
					entityId={CRADLE_RELEASE.id}
					entityName={CRADLE_RELEASE.title}
				/>
			</QueryClientProvider>
			<Inspector enabled={props.scootch} />
		</>
	)
}

function ReleaseStoryRedirect() {
	onMount(() =>
		globalThis.location.assign(
			"/iframe.html?id=view-release--default&viewMode=story",
		),
	)
	return null
}

function RedesignHistory(props: HistoryArgs) {
	const items = () => historyDatasets[props.dataset]
	const queryClient = new QueryClient({
		defaultOptions: { queries: { staleTime: Infinity } },
	})
	createRenderEffect(() => {
		const entries = items()
		queryClient.setQueryData(
			entityCorrectionsOptions({
				path: entityPath("Release", CRADLE_RELEASE.id),
			}).queryKey,
			{ status: "Ok", data: entries },
		)
		for (const item of history) {
			const { author } = entries.find((entry) => entry.id === item.id) ?? item
			const detail: CorrectionDetail = {
				id: item.id,
				type: item.type,
				created_at: item.created_at,
				handled_at: item.handled_at,
				status: "Approved",
				users: [
					{ ...author, role: "Author" },
					{ ...author, role: "Moderator" },
				],
				latest_submission_id: item.submission_id,
				review: null,
				proposed_changes: changesForCorrection(item.id),
				entity_id: CRADLE_RELEASE.id,
				entity_type: "Release",
				entity_name: CRADLE_RELEASE.title,
				comments: { items: [], next_cursor: null, active_count: 0 },
			}
			queryClient.setQueryData(
				getCorrectionOptions({ path: { id: item.id } }).queryKey,
				{ status: "Ok", data: detail },
			)
			for (const base of history) {
				if (base.id === item.id) continue
				queryClient.setQueryData(
					compareCorrectionsOptions({
						path: { id1: base.id, id2: item.id },
					}).queryKey,
					{ status: "Ok", data: releaseDiff(base, item) },
				)
			}
		}
	})
	onCleanup(() => queryClient.clear())

	const root = createRootRoute()
	const historyRoute = createRoute({
		getParentRoute: () => root,
		path: "/release/$id/corrections",
		component: function component() {
			return (
				<ReleaseCorrectionHistoryPage
					release={CRADLE_RELEASE}
					items={items()}
					styles={[
						styles.canvas,
						import.meta.env.DEV && props.scootch
							? styles.inspectorClearance
							: undefined,
					]}
				/>
			)
		},
	})
	const correctionRoute = createRoute({
		getParentRoute: () => root,
		path: "/correction/$id",
		validateSearch: CorrectionRoute.options.validateSearch,
		component: function component() {
			const params = correctionRoute.useParams()
			const search = correctionRoute.useSearch()
			const navigate = correctionRoute.useNavigate()
			return (
				<>
					<PageLayout styles={styles.navigation}>
						<Link
							to="/release/$id/corrections"
							params={{ id: CRADLE_RELEASE.id.toString() }}
							{...stylex.attrs(
								link.base,
								link.secondary,
								link.withUnderline,
								styles.backLink,
							)}
						>
							<span
								aria-hidden="true"
								{...stylex.attrs(controlIconStyles.slot)}
							>
								<ArrowLeftIcon {...stylex.attrs(styles.icon)} />
							</span>
							<span>Correction history</span>
						</Link>
					</PageLayout>
					<CorrectionDetailPage
						correctionId={Number(params().id)}
						compareId={search().compare}
						onCompareIdChange={(compare) =>
							void navigate({ search: { compare } })
						}
					/>
				</>
			)
		},
	})
	const releaseRoute = createRoute({
		getParentRoute: () => root,
		path: "/release/$id",
		component: ReleaseStoryRedirect,
	})
	const router = createRouter({
		routeTree: root.addChildren([historyRoute, correctionRoute, releaseRoute]),
		history: createMemoryHistory({
			initialEntries: [`/release/${CRADLE_RELEASE.id}/corrections`],
		}),
	})
	return (
		<QueryClientProvider client={queryClient}>
			<RouterProvider router={router} />
			<Inspector enabled={props.scootch} />
		</QueryClientProvider>
	)
}

const meta = {
	title: "View/Release/Correction History",
	component: CurrentHistory,
	decorators: [withStoryRouter],
	parameters: {
		layout: StoryLayout.FullScreen,
		tanstackRouter: {
			initialEntry: `/release/${CRADLE_RELEASE.id}/corrections`,
		},
	},
	args: { dataset: "Demo", scootch: false },
	argTypes: {
		dataset: {
			name: "Dataset",
			control: "inline-radio",
			options: Object.keys(historyDatasets),
		},
		scootch: { control: "boolean" },
	},
} satisfies Meta<HistoryArgs>

export default meta
type Story = StoryObj<typeof meta>

export const Current: Story = {}

export const Redesign: Story = {
	decorators: [withStoryState, withStoryApi(responses)],
	parameters: {
		docs: {
			description: {
				story:
					"The release correction history and before/after values are Storybook fixtures. Diff values use the shared Cradle release data. Open a record to compare adjacent revisions; the first revision has no baseline.",
			},
		},
	},
	args: { dataset: "Edge cases", scootch: true },
	render: RedesignHistory,
}
