import { useEffect, useState } from "react";
import { api } from "./api";
import { formatInr, formatPsf, STATUS_LABEL, summarisePrices } from "./format";
import type { Load } from "./useData";
import { useData } from "./useData";
import type { BuildingDetail, ListingRow, ProjectDetail, SaleRow } from "./types";

type Route = { page: "areas" } | { page: "area"; area: string } | { page: "project"; key: string };

function parse(hash: string): Route {
  const parts = hash.replace(/^#\/?/, "").split("/").map(decodeURIComponent);
  if (parts[0] === "area" && parts[1]) return { page: "area", area: parts[1] };
  if (parts[0] === "project" && parts[1]) return { page: "project", key: parts[1] };
  return { page: "areas" };
}

function useRoute(): Route {
  const [route, setRoute] = useState<Route>(() => parse(window.location.hash));
  useEffect(() => {
    const on = () => setRoute(parse(window.location.hash));
    window.addEventListener("hashchange", on);
    return () => window.removeEventListener("hashchange", on);
  }, []);
  return route;
}

function Async<T>({ load, children }: { load: Load<T>; children: (d: T) => JSX.Element }) {
  if (load.state === "loading") return <p className="muted">Loading…</p>;
  if (load.state === "error")
    return (
      <p className="error" role="alert">
        Could not load data: {load.message}. Is the API running on port 8080?
      </p>
    );
  return children(load.data);
}

const DemoBadge = ({ title = "Generated demo data, not real market figures" }: { title?: string }) => (
  <span className="badge demo" title={title}>
    DEMO DATA
  </span>
);

export function App() {
  const route = useRoute();
  return (
    <div className="shell">
      <header>
        <a href="#/" className="brand">
          Pune Flat Tracker
        </a>
        <span className="muted">MahaRERA projects, inventory and prices</span>
      </header>
      <main>
        {route.page === "areas" && <Areas />}
        {route.page === "area" && <Projects area={route.area} />}
        {route.page === "project" && <Project projectKey={route.key} />}
      </main>
    </div>
  );
}

function Areas() {
  const load = useData(() => api.areaPrices(), []);
  return (
    <section>
      <h1>Areas</h1>
      <Async load={load}>
        {(areas) => (
          <>
            {areas.some((a) => a.includesDemoData) && (
              <p className="notice">
                Prices shown are <strong>generated demo data</strong>, not real transactions or listings.
              </p>
            )}
            <div className="grid">
              {areas.map((a) => (
                <a key={a.area} className="card" href={`#/area/${encodeURIComponent(a.area)}`}>
                  <h2>
                    {a.area} {a.includesDemoData && <DemoBadge />}
                  </h2>
                  <dl>
                    <dt>Asking</dt>
                    <dd>{formatPsf(a.askingPsf)}</dd>
                    <dt>Registered</dt>
                    <dd>{formatPsf(a.registeredPsf)}</dd>
                  </dl>
                  <p className="muted">
                    {a.listingCount} listings · {a.transactionCount} transactions
                  </p>
                </a>
              ))}
            </div>
          </>
        )}
      </Async>
    </section>
  );
}

function Projects({ area }: { area: string }) {
  const [status, setStatus] = useState("");
  const load = useData(() => api.projects(area, status), [area, status]);
  return (
    <section>
      <p>
        <a href="#/">← All areas</a>
      </p>
      <h1>{area}</h1>
      <label className="filter">
        Status{" "}
        <select value={status} onChange={(e) => setStatus(e.target.value)}>
          <option value="">All</option>
          <option value="UNDER_CONSTRUCTION">Under construction</option>
          <option value="COMPLETED">Completed</option>
        </select>
      </label>
      <Async load={load}>
        {(page) =>
          page.items.length === 0 ? (
            <p className="muted">No projects match.</p>
          ) : (
            <table>
              <thead>
                <tr>
                  <th>Project</th>
                  <th>Developer</th>
                  <th>Status</th>
                  <th>Possession</th>
                  <th>Booked</th>
                </tr>
              </thead>
              <tbody>
                {page.items.map((p) => (
                  <tr key={p.projectKey}>
                    <td>
                      <a href={`#/project/${encodeURIComponent(p.projectKey)}`}>{p.name}</a>
                      <div className="muted small">{p.reraNumber ?? "Old project, no RERA number"}</div>
                    </td>
                    <td>{p.developer}</td>
                    <td>{STATUS_LABEL[p.status] ?? p.status}</td>
                    <td>{p.possessionDate ?? "–"}</td>
                    <td>
                      <Bar booked={p.bookedUnits} total={p.totalUnits} />
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )
        }
      </Async>
    </section>
  );
}

function Bar({ booked, total }: { booked: number; total: number }) {
  const pct = total > 0 ? Math.round((booked / total) * 100) : 0;
  return (
    <div className="bar" title={`${booked} of ${total} booked`}>
      <div className="fill" style={{ width: `${pct}%` }} />
      <span>
        {booked}/{total}
      </span>
    </div>
  );
}

function Project({ projectKey }: { projectKey: string }) {
  const detail = useData(() => api.project(projectKey), [projectKey]);
  const prices = useData(() => api.prices(projectKey), [projectKey]);
  return (
    <section>
      <Async load={detail}>
        {(p) => (
          <>
            <p>
              <a href={`#/area/${encodeURIComponent(p.area)}`}>← {p.area}</a>
            </p>
            <Header p={p} />
            <h2>Buildings and inventory</h2>
            <div className="grid">
              {p.buildings.map((b) => (
                <Building key={b.name} b={b} />
              ))}
            </div>
          </>
        )}
      </Async>
      <h2>Prices</h2>
      <Async load={prices}>{(pr) => <Prices sales={pr.transactions} listings={pr.listings} />}</Async>
    </section>
  );
}

function Header({ p }: { p: ProjectDetail }) {
  return (
    <>
      <h1>{p.name}</h1>
      <p className="muted">
        {p.developer} · {STATUS_LABEL[p.status] ?? p.status}
        {p.possessionDate && ` · possession ${p.possessionDate}`} · {p.reraNumber ?? "Old project, no RERA number"}
      </p>
      {p.address && <p>{p.address}</p>}
    </>
  );
}

function Building({ b }: { b: BuildingDetail }) {
  return (
    <div className="card">
      <h3>{b.name}</h3>
      {b.inventory.length === 0 ? (
        <p className="muted">No inventory data.</p>
      ) : (
        <table className="compact">
          <tbody>
            {b.inventory.map((i) => (
              <tr key={`${i.unitType}-${i.carpetAreaSqft}`}>
                <td>
                  {i.unitType}
                  <div className="muted small">{i.carpetAreaSqft} sq ft carpet</div>
                </td>
                <td>
                  <Bar booked={i.bookedUnits} total={i.totalUnits} />
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}

function Prices({ sales, listings }: { sales: SaleRow[]; listings: ListingRow[] }) {
  const s = summarisePrices(sales, listings);
  const demo = sales.some((x) => x.demo) || listings.some((x) => x.demo);
  if (sales.length === 0 && listings.length === 0) return <p className="muted">No price data for this project yet.</p>;
  return (
    <>
      {demo && (
        <p className="notice">
          These prices are <strong>generated demo data</strong>, not real transactions or listings.
        </p>
      )}
      <div className="summary">
        <div>
          <span className="muted">Avg asking</span>
          <strong>{formatPsf(s.askingPsf)}</strong>
        </div>
        <div>
          <span className="muted">Avg registered</span>
          <strong>{formatPsf(s.registeredPsf)}</strong>
        </div>
        <div>
          <span className="muted">Asking vs registered</span>
          <strong>{s.premiumPct == null ? "–" : `${s.premiumPct >= 0 ? "+" : ""}${s.premiumPct.toFixed(1)}%`}</strong>
        </div>
      </div>
      <h3>Asking prices ({listings.length})</h3>
      <PriceTable
        rows={listings.map((l) => ({
          key: `${l.building}-${l.flatNumber}-${l.capturedOn}`, building: l.building, flat: l.flatNumber,
          type: l.unitType, area: l.carpetAreaSqft, price: l.askingPriceInr, date: l.capturedOn, demo: l.demo,
        }))}
        dateLabel="Listed"
      />
      <h3>Registered transactions ({sales.length})</h3>
      <PriceTable
        rows={sales.map((x) => ({
          key: `${x.building}-${x.flatNumber}-${x.registeredOn}`, building: x.building, flat: x.flatNumber,
          type: x.unitType, area: x.carpetAreaSqft, price: x.agreementValueInr, date: x.registeredOn, demo: x.demo,
        }))}
        dateLabel="Registered"
      />
    </>
  );
}

interface Row { key: string; building: string; flat: string; type: string; area: number; price: number; date: string; demo: boolean }

function PriceTable({ rows, dateLabel }: { rows: Row[]; dateLabel: string }) {
  if (rows.length === 0) return <p className="muted">None.</p>;
  return (
    <div className="scroll">
      <table>
        <thead>
          <tr>
            <th>Flat</th>
            <th>Type</th>
            <th>Carpet</th>
            <th>Price</th>
            <th>Per sq ft</th>
            <th>{dateLabel}</th>
            <th />
          </tr>
        </thead>
        <tbody>
          {rows.map((r) => (
            <tr key={r.key}>
              <td>
                {r.flat}
                <div className="muted small">{r.building}</div>
              </td>
              <td>{r.type}</td>
              <td>{r.area} sq ft</td>
              <td>{formatInr(r.price)}</td>
              <td>{formatPsf(r.price / r.area)}</td>
              <td>{r.date}</td>
              <td>{r.demo && <DemoBadge />}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
