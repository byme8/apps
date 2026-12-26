import { SHARED_OPTIONS, type OptionValue, type SessionOption } from "../../../protocol";
import { requireOption } from "../../checks";
import { FIRST, type Persona } from "../persona";
import { AGENTS, DEFAULT, LARGE, type Model } from "./models";

const USUAL_EFFORT = "medium";

export class Options {
  private model: Model;
  private effort = USUAL_EFFORT;
  private fast = false;
  private agent = DEFAULT;
  private currentMode = DEFAULT;

  constructor(private readonly persona: Persona = FIRST) {
    this.model = persona.models[0] ?? LARGE;
  }

  get mode(): string {
    return this.currentMode;
  }

  list(): SessionOption[] {
    const options = [
      this.modelOption(),
      this.effortOption(),
      this.fastOption(),
      this.modeOption(),
      this.agentOption(),
    ];

    return options.filter((option) => option !== undefined);
  }

  set(id: string, value: OptionValue): void {
    requireOption(this.list(), id, value);

    if (typeof value === "boolean") {
      this.fast = value;
    } else {
      this.choose(id, value);
    }
  }

  setMode(mode: string): void {
    this.currentMode = mode;
  }

  private choose(id: string, value: string): void {
    switch (id) {
      case SHARED_OPTIONS.model:
        this.setModel(this.persona.models.find((model) => model.value === value) ?? this.model);
        break;
      case SHARED_OPTIONS.effort:
        this.effort = value;
        break;
      case SHARED_OPTIONS.mode:
        this.setMode(value);
        break;
      case "agent":
        this.agent = value;
        break;
    }
  }

  private setModel(model: Model): void {
    this.model = model;
    this.fast = this.fast && model.hasFast;

    if (model.efforts.length === 0) {
      this.effort = DEFAULT;
    } else if (!model.efforts.some(({ value }) => value === this.effort)) {
      this.effort = USUAL_EFFORT;
    }

    if (!this.persona.modesOf(model).some(({ value }) => value === this.currentMode)) {
      this.currentMode = DEFAULT;
    }
  }

  private modelOption(): SessionOption {
    const values = this.persona.models.map(({ value, name, description = "", efforts }) => ({
      value,
      name,
      description,
      efforts: efforts.map((effort) => effort.value),
    }));

    const id = SHARED_OPTIONS.model;

    return { id, name: "Model", value: this.model.value, groups: [{ values }] };
  }

  private effortOption(): SessionOption | undefined {
    if (this.model.efforts.length === 0) {
      return undefined;
    }

    return {
      id: SHARED_OPTIONS.effort,
      name: "Effort",
      description: "How hard the model thinks",
      value: this.effort,
      groups: [{ values: this.model.efforts }],
    };
  }

  private fastOption(): SessionOption | undefined {
    if (!this.model.hasFast) {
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

  private modeOption(): SessionOption {
    return {
      id: SHARED_OPTIONS.mode,
      name: "Mode",
      description: "What it may do without asking",
      value: this.currentMode,
      groups: [{ values: this.persona.modesOf(this.model) }],
    };
  }

  private agentOption(): SessionOption | undefined {
    if (!this.persona.hasAgents) {
      return undefined;
    }

    return {
      id: "agent",
      name: "Agent",
      description: "The agent that leads the conversation",
      value: this.agent,
      groups: [{ values: AGENTS }],
    };
  }
}
