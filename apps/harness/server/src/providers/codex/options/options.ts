import { type OptionValue, SHARED_OPTIONS, type SessionOption } from "../../../protocol";
import { capitalised } from "../../../text";
import { requireOption } from "../../checks";
import type { Model, OpenedThread, Requirements } from "../link/types";
import { OWN_SETTINGS, modeOf, modeOption, modeSettings } from "./modes";

type Chosen = { model?: string; effort?: string; serviceTier?: string };
type ForTurn = Chosen & ReturnType<typeof modeSettings>;

const FAST_TIER = "priority";
const STANDARD_TIER = "default";

function effortsOf(model: Model | undefined): string[] {
  return model?.supportedReasoningEfforts.map(({ reasoningEffort }) => reasoningEffort) ?? [];
}

function hasFast(model: Model | undefined): boolean {
  return model?.serviceTiers.some(({ id }) => id === FAST_TIER) ?? false;
}

export class Options {
  private readonly chosen: Chosen = {};
  mode: string;
  private modeIsChosen = false;
  private model: string;
  private effort: string | undefined;
  private fast: boolean;

  constructor(
    private readonly models: Model[],
    opened: OpenedThread,
    private readonly requirements: Requirements,
  ) {
    const { model, reasoningEffort, serviceTier } = opened;

    this.model = model;
    this.effort = reasoningEffort ?? this.current?.defaultReasoningEffort;
    this.fast = serviceTier === FAST_TIER;
    this.mode = modeOf(opened);
  }

  forTurn(): ForTurn {
    const { mode, model, effort } = this;
    const settings = this.modeIsChosen ? modeSettings(mode, { model, effort }) : {};

    return { ...this.chosen, ...settings };
  }

  list(running?: string): SessionOption[] {
    const options = [
      this.modelOption(),
      this.effortOption(),
      this.fastOption(),
      modeOption(this.mode, this.requirements, running),
    ];

    return options.filter((option) => option !== undefined);
  }

  set(id: string, value: OptionValue, running?: string): void {
    requireOption(this.list(running), id, value);

    switch (id) {
      case SHARED_OPTIONS.model:
        return this.setModel(value as string);
      case SHARED_OPTIONS.effort:
        return this.setEffort(value as string);
      case SHARED_OPTIONS.fast:
        return this.setFast(value as boolean);
      case SHARED_OPTIONS.mode:
        return this.setMode(value as string);
    }
  }

  private get current(): Model | undefined {
    return this.models.find(({ model }) => model === this.model);
  }

  private setModel(model: string): void {
    this.model = model;
    this.chosen.model = model;

    const { current } = this;
    const isKept = this.effort !== undefined && effortsOf(current).includes(this.effort);
    const effort = isKept ? this.effort : current?.defaultReasoningEffort;

    if (effort !== undefined) {
      this.setEffort(effort);
    }

    if (this.fast && !hasFast(current)) {
      this.setFast(false);
    }
  }

  private setEffort(effort: string): void {
    this.effort = effort;
    this.chosen.effort = effort;
  }

  private setFast(fast: boolean): void {
    this.fast = fast;
    this.chosen.serviceTier = fast ? FAST_TIER : STANDARD_TIER;
  }

  private setMode(mode: string): void {
    this.modeIsChosen = this.modeIsChosen || mode !== OWN_SETTINGS;
    this.mode = mode;
  }

  private modelOption(): SessionOption {
    const values = this.models.map((model) => ({
      value: model.model,
      name: model.displayName,
      description: model.description,
      efforts: effortsOf(model),
    }));

    const unlisted = { value: this.model, name: this.model };

    return {
      id: SHARED_OPTIONS.model,
      name: "Model",
      value: this.model,
      groups: [{ values: this.current ? values : [unlisted, ...values] }],
    };
  }

  private effortOption(): SessionOption | undefined {
    const efforts = effortsOf(this.current);

    if (this.effort === undefined || efforts.length === 0) {
      return undefined;
    }

    return {
      id: SHARED_OPTIONS.effort,
      name: "Effort",
      description: "How hard the model thinks",
      value: this.effort,
      groups: [{ values: efforts.map((value) => ({ value, name: capitalised(value) })) }],
    };
  }

  private fastOption(): SessionOption | undefined {
    if (!hasFast(this.current)) {
      return undefined;
    }

    return {
      id: SHARED_OPTIONS.fast,
      name: "Fast mode",
      description: "Faster replies on the models that have it",
      value: this.fast,
      groups: [],
    };
  }
}
