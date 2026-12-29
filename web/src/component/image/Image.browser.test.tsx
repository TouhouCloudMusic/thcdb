import {
	cleanup,
	render,
	screen,
	waitFor,
	within,
} from "@solidjs/testing-library"
import { http, HttpResponse } from "msw/http"
import { createSignal } from "solid-js"
import { afterEach, describe, expect, it, vi } from "vitest"
import { userEvent } from "vitest/browser"

import { Dialog } from "~/component/dialog"
import { I18NProvider } from "~/state/i18n"
import { worker } from "~/test/browser"

import { Image } from "."

const artwork =
	'<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"/>'
const artworkDataUrl = `data:image/svg+xml,${encodeURIComponent(artwork)}`
const fallbackLabels = {
	[Image.State.Loading]: "Loading",
	[Image.State.Error]: "Failed",
	[Image.State.Missing]: "Missing",
}

function failImage() {
	screen.getByRole("img").dispatchEvent(new Event("error"))
}

describe("image", () => {
	afterEach(cleanup)

	it("shows the fallback for the current image source", async () => {
		expect.hasAssertions()
		const [src, setSrc] = createSignal<string>()
		render(() => (
			<Image.Root url={src()}>
				<Image.Fallback>
					{(state) => <output>{fallbackLabels[state]}</output>}
				</Image.Fallback>
				<Image.Img alt="Artwork" />
			</Image.Root>
		))
		expect(screen.getByRole("status")).toHaveTextContent("Missing")

		setSrc("data:image/png,invalid")
		await expect(screen.findByText("Failed")).resolves.toBeVisible()

		setSrc(artworkDataUrl)
		expect(screen.getByRole("status")).toHaveTextContent("Loading")
		await waitFor(() =>
			expect(screen.queryByRole("status")).not.toBeInTheDocument(),
		)
		expect(screen.getByRole("img", { name: "Artwork" })).toBeVisible()

		setSrc(undefined)
		expect(screen.getByRole("status")).toHaveTextContent("Missing")
	})

	it("recovers after a transient failure at the same thumbnail URL", async () => {
		expect.hasAssertions()
		const requests: string[] = []
		worker.use(
			http.get("*/api/public/image/retry.svg", ({ request }) => {
				requests.push(request.url)
				if (requests.length === 1)
					return new HttpResponse(null, { status: 503 })
				return new HttpResponse(artwork, {
					headers: { "Content-Type": "image/svg+xml" },
				})
			}),
		)

		render(() => (
			<Image.Root
				url="retry.svg"
				size={6}
			>
				<Image.Img alt="Artwork" />
			</Image.Root>
		))
		const url = new URL(
			"/api/public/image/retry.svg?size=6&v=1",
			globalThis.location.href,
		)
		await waitFor(
			() => {
				expect(screen.getByRole("img")).toHaveProperty("naturalWidth", 16)
			},
			{ timeout: 3000 },
		)
		expect(requests).toStrictEqual([url.href, url.href])
	})

	it("restarts backoff on manual retry and stops after five automatic retries", ({
		onTestFinished,
	}) => {
		expect.hasAssertions()
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] })
		const random = vi.spyOn(Math, "random").mockReturnValue(0.25)
		onTestFinished(() => {
			random.mockRestore()
			vi.useRealTimers()
		})
		render(() => (
			<I18NProvider initialLocale="en">
				<Image.Root url="/logo.svg">
					<Image.Fallback />
					<Image.Img alt="Artwork" />
					<Image.RetryButton />
				</Image.Root>
			</I18NProvider>
		))

		failImage()
		vi.advanceTimersByTime(900)
		failImage()
		vi.advanceTimersByTime(500)
		screen.getByRole("button", { name: "Retry" }).click()
		expect(screen.queryByRole("button")).not.toBeInTheDocument()
		for (const delay of [900, 1800, 3600, 7200, 14400]) {
			failImage()
			vi.advanceTimersByTime(delay - 1)
			expect(screen.queryByRole("img")).not.toBeInTheDocument()
			vi.advanceTimersByTime(1)
		}
		failImage()
		vi.advanceTimersByTime(60_000)
		expect(screen.queryByRole("img")).not.toBeInTheDocument()
		screen.getByRole("button", { name: "Retry" }).click()
		expect(screen.getByRole("img")).toHaveAttribute(
			"src",
			new URL("/logo.svg", globalThis.location.href).href,
		)
	})

	it("opens the original from a thumbnail", async () => {
		expect.hasAssertions()
		const pathname = "/api/public/image/artwork.svg"
		const originalUrl = new URL(pathname, globalThis.location.href)
		worker.use(
			http.get(
				`*${pathname}`,
				() =>
					new HttpResponse(artwork, {
						headers: { "Content-Type": "image/svg+xml" },
					}),
			),
		)

		render(() => (
			<I18NProvider initialLocale="en">
				<Image.Root
					url="artwork.svg"
					size={6}
				>
					<Image.Preview alt="Original artwork">
						<Dialog.Trigger
							type="button"
							aria-label="Enlarge artwork"
						>
							<Image.Img alt="Artwork thumbnail" />
						</Dialog.Trigger>
					</Image.Preview>
				</Image.Root>
			</I18NProvider>
		))

		const thumbnail = screen.getByRole("img", { name: "Artwork thumbnail" })
		expect(thumbnail).toHaveAttribute("src", `${originalUrl.href}?size=6&v=1`)

		await userEvent.click(
			screen.getByRole("button", { name: "Enlarge artwork" }),
		)
		const preview = await screen.findByRole("dialog", {
			name: "Enlarged image",
		})
		expect(
			within(preview).getByRole("img", { name: "Original artwork" }),
		).toHaveAttribute("src", originalUrl.href)
	})
})
