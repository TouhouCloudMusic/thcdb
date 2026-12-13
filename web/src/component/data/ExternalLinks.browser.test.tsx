import { cleanup, render, screen } from "@solidjs/testing-library"
import { afterEach, describe, expect, it } from "vitest"

import { I18NProvider } from "~/state/i18n"

import { ExternalLinks } from "./ExternalLinks"

describe("external links", () => {
	afterEach(cleanup)

	it("shows invalid external links as plain text alongside clickable HTTP and HTTPS links", () => {
		const links = [
			"http://example.com/one",
			"https://[invalid",
			"https://example.com/two%20words",
		]
		render(() => (
			<I18NProvider initialLocale="en">
				<ExternalLinks links={links} />
			</I18NProvider>
		))

		expect(
			screen.getAllByRole("listitem").map((item) => item.textContent),
		).toStrictEqual([
			"example.com/one",
			"https://[invalid",
			"example.com/two%20words",
		])
		expect(
			screen.getAllByRole("link").map((link) => link.getAttribute("href")),
		).toStrictEqual([
			"http://example.com/one",
			"https://example.com/two%20words",
		])
	})
})
