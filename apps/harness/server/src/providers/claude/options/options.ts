import type {
  FastModeState,
  PermissionMode,
  Query,
  SDKControlInitializeResponse,
} from "@anthropic-ai/claude-agent-sdk";

import { SHARED_OPTIONS, type OptionValue, type SessionOption } from "../../../protocol";
import { requireOption } from "../../checks";
import { listOptions } from "./list";
import { offersAuto, withoutAuto } from "./modes";
import {
  DEFAULT,
  type FlagSettings,
  type OptionsState,
  type SettingsQuery,
  stateAtStart,
} from "./state";

export class Options {
  private constructor(
    private readonly query: SettingsQuery,
    private readonly state: OptionsState,
  ) {}

  static async read(query: Query, started: SDKControlInitializeResponse): Promise<Options> {
    const options = new Options(query, stateAtStart(started));

    await options.refresh();

    return options;
  }

  list(): SessionOption[] {
    return listOptions(this.state);
  }

  noticeMode(mode: PermissionMode | undefined): boolean {
    if (mode === undefined || mode === this.state.mode) {
      return false;
    }

    this.state.mode = mode;

    return true;
  }

  noticeFast(reported: FastModeState | undefined): boolean {
    const fast = reported === undefined ? this.state.fast : reported !== "off";
    const changed = fast !== this.state.fast;

    this.state.fast = fast;

    return changed;
  }

  async set(id: string, value: OptionValue): Promise<void> {
    requireOption(this.list(), id, value);
    await this.apply(id, value);
    await this.refresh();

    if (id === SHARED_OPTIONS.model && this.state.mode === "auto" && !offersAuto(this.state)) {
      await this.setMode(withoutAuto(this.state));
    }
  }

  private async refresh(): Promise<void> {
    this.state.inForce = (await this.query.getSettings?.()) ?? {};
  }

  private async apply(id: string, value: OptionValue): Promise<void> {
    switch (id) {
      case SHARED_OPTIONS.model:
        return this.setModel(value as string);
      case SHARED_OPTIONS.effort:
        return this.setEffort(value as string);
      case SHARED_OPTIONS.fast:
        return this.setFast(value as boolean);
      case "ultracode":
        return this.applyFlags({ ultracode: value as boolean });
      case SHARED_OPTIONS.mode:
        return this.setMode(value as PermissionMode);
      case "agent":
        return this.applyFlags({ agent: value === DEFAULT ? null : value } as FlagSettings);
    }
  }

  private async applyFlags(settings: FlagSettings): Promise<void> {
    await this.query.applyFlagSettings(settings);
  }

  private async setModel(model: string): Promise<void> {
    await this.query.setModel(model);
    this.state.chosenModel = model;
  }

  private async setEffort(effort: string): Promise<void> {
    const isDefault = effort === DEFAULT;
    const effortLevel = isDefault ? null : effort;
    const keptUltracode = this.state.inForce.applied?.ultracodeRequested ? { ultracode: true } : {};

    await this.applyFlags({ effortLevel, ...keptUltracode } as FlagSettings);
    this.state.choseDefaultEffort = isDefault;
  }

  private async setFast(fast: boolean): Promise<void> {
    if (fast) {
      await this.applyFlags({ fastMode: false });
    }

    await this.applyFlags({ fastMode: fast });
    this.state.fast = fast;
  }

  private async setMode(mode: PermissionMode): Promise<void> {
    const answer = await this.query.setPermissionMode(mode);

    this.state.mode = answer?.mode ?? mode;
  }
}
